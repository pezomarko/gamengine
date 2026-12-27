//! Who is drawn as what (MODELS.md 8, 9): every body gets its frame's mannequin at once and
//! its model when the cache has it; the shared animation set poses both. Also the offline
//! crowd used to benchmark a town full of avatars.

use std::collections::{HashMap, HashSet};

use glam::{Mat4, Vec3};
use gm_bsp::Bsp;
use gm_core::sim::anim;
use gm_core::trace::{CollisionWorld, Hull};
use gm_core::vocab::Status;
use gm_model::Model;
use gm_model::anim::{Act, Animator, Held, Motion};
use gm_model::clips::{ClipSet, hold};
use gm_model::format::TextureFormat;
use gm_model::grip::{Grip, Rig};
use gm_model::hand::{self, HandShape, Shapes};
use gm_model::mannequin::{self, MANNEQUIN_TEXTURE_SIZE, MANNEQUIN_TINT, Shape};
use gm_model::rest::{self, Fit, Ground, Rest};
use gm_model::{ModelId, Patch, Pose, patch, rig};

use crate::cache::{CacheStats, ModelCache};
#[cfg(not(target_arch = "wasm32"))]
use crate::cache::{DirSource, ModelSource, default_cache_dir};
use crate::characters::{CharacterDraw, Characters, ModelInfo, Veil};
use crate::content::Content;
use crate::render::{EntityDraw, Gpu};
use crate::{Error, Options};
use gm_net::control::BODY_PLACES;

/// Key of the own body among the animators.
/// The paperdoll's key: its own animation track.
pub const DOLL: u32 = u32::MAX - 1;
pub const OWN: u32 = u32::MAX;
/// Bodies not seen for this many frames lose their animation state.
const FORGET_AFTER_FRAMES: u64 = 120;
/// A dressed body's composite (LOOK.md 6.6) nobody has worn for this many frames leaves
/// the GPU; its patches stay. A body's atlas nothing was composed from for as long leaves the
/// CPU, and is read again for the next outfit.
const COMPOSITE_FORGET_FRAMES: u64 = 900;
/// The lightmap is stored at half brightness (`Renderer::lightmap_scale`).
const LIGHT_SCALE: f32 = 2.0;
/// A body is never darker than this: a silhouette must stay readable in a dark corner.
const MIN_LIGHT: f32 = 0.35;
const MAX_LIGHT: f32 = 1.6;

/// Element colours of the aspect ring (MATRIX.md 5 order: fire, water, grass, electric,
/// ground, air).
pub const ASPECT_COLOURS: [[f32; 3]; 6] = [
    [1.0, 0.42, 0.10],
    [0.30, 0.55, 1.0],
    [0.35, 0.80, 0.30],
    [1.0, 0.90, 0.20],
    [0.62, 0.50, 0.34],
    [0.85, 0.95, 1.0],
];

/// Where models come from when the store does not have them: a blocking source for the
/// loader threads natively, an async one in the browser (WEB.md 4).
#[cfg(not(target_arch = "wasm32"))]
pub type Source = std::sync::Arc<dyn ModelSource>;
#[cfg(target_arch = "wasm32")]
pub type Source = std::rc::Rc<dyn crate::web::store::WebSource>;

/// One body to draw this frame.
#[derive(Clone, Copy, Debug)]
pub struct Body {
    /// Entity id, or `OWN`.
    pub key: u32,
    /// Hull origin (24 u above the feet).
    pub origin: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    /// `gm_core::sim::anim` state.
    pub anim: u8,
    /// Crouched (MODES.md 3.5): the squat over the stance, the body `CROUCH_DROP` lower.
    pub crouched: bool,
    /// Frame and aspect mask as in the snapshot's spawn info.
    pub frame: u8,
    pub aspects: u8,
    /// The body it is (BODIES.md 3.1), an index into the pack's bodies, when the zone
    /// said one: it wears its body's official look (CONTENT.md 3.2) before its frame's.
    pub body: Option<u16>,
    /// The official look its row names (`Look.body`), as a slot of the character
    /// renderer once it is on the GPU: worn before its body's and its frame's.
    pub named: Option<usize>,
    /// Status mask (the aura).
    pub status: u32,
    pub model: Option<ModelId>,
    /// Distance from the camera: nearest wearers load first.
    pub distance: f32,
    /// Just hit: 1 running down to 0, drawn as a flash of light on the body (LOOK.md 13).
    pub lit: f32,
    /// The prop it holds (LOOK.md 6), as a slot of the character renderer, when the
    /// bundle has it on the GPU.
    pub prop: Option<usize>,
    /// The prop in its off hand (LOOK.md 6.5: a shield), the same way.
    pub off: Option<usize>,
    /// The overlays of the armour it wears (LOOK.md 6.6, EQUIPMENT.md 5.2), one a body
    /// place in the wire's order, the same way, each drawn over it with its pose; and
    /// the bones whose parts of the body they cover between them, not drawn.
    pub worn: [Option<usize>; BODY_PLACES],
    pub hide: u32,
    /// The cloth patches of the armour it wears (LOOK.md 6.6), one a body place the same
    /// way, as ids of the avatars' patch registry (`add_patch`): laid into its official
    /// avatar's atlas, the body drawn once with the composite; a body with a model of its
    /// own, or the mannequin, wears them unseen.
    pub patches: [Option<usize>; BODY_PLACES],
    /// Out of a fight (LOOK.md 6.7): `prop` rests on the back at `prop_back` instead of
    /// in the right fist, and `off` beside it instead of in the left.
    pub sheathed: bool,
}

/// Overlays in the body's places in the order given, and the bones they cover between
/// them: the offline fitting room's `--worn`, where a key is any armour's and the place
/// does not matter to the drawing.
#[cfg(not(target_arch = "wasm32"))]
pub fn places(list: &[(usize, u32)]) -> ([Option<usize>; BODY_PLACES], u32) {
    let mut worn = [None; BODY_PLACES];
    let mut hide = 0;
    for (i, (slot, covers)) in list.iter().take(BODY_PLACES).enumerate() {
        worn[i] = Some(*slot);
        hide |= covers;
    }
    (worn, hide)
}

struct Track {
    animator: Animator,
    last: Vec3,
    seen: u64,
    /// Its way down to the ground and up again (LOOK.md 13.15), and the ground it found there.
    rest: Rest,
    ground: Option<Found>,
    /// As it was last drawn: what the points of its pose are read from (`points`).
    posed: Option<Posed>,
    /// How its hands are closed (MODELS.md 9.2).
    hands: Shapes,
}

/// A body as it was drawn: in which frame, with what model, posed how and where in the world,
/// the grips' rows of what its right hand and its off hand hold, and whether that rests on
/// its back (`on_back`).
#[derive(Clone, Copy)]
struct Posed {
    frame: u64,
    slot: usize,
    pose: Pose,
    world: Mat4,
    on_back: bool,
    grips: [Option<Grip>; 2],
}

/// A body as the grips are solved on it (LOOK.md 6.3): its own joints, hull and hands.
fn rig_of(info: &ModelInfo) -> Rig<'_> {
    Rig {
        pivots: &info.pivots,
        mask: info.mask,
        hull: info.hull,
        hands: info.hands,
    }
}

/// Where what a hand holds is drawn out of the sheath, over the pose `skin` (LOOK.md 6.3): by
/// its grip's row, in the hand the row gives it (`off`: what is worn in the off hand), seated
/// on that palm (`Grip::attach`); by the plain grip without a row.
fn in_hand(info: &ModelInfo, skin: &[Mat4; rig::BONES], grip: Option<Grip>, off: bool) -> Mat4 {
    let grip = grip.unwrap_or_default();
    grip.attach(grip.hand(off), &rig_of(info), skin)
}

/// A sheathed prop's own turn on the back (LOOK.md 6.7): nothing without a row.
fn back_turn(grip: Option<Grip>) -> Mat4 {
    grip.map_or(Mat4::IDENTITY, |g| g.on_back())
}

/// What each hand of a body has in it this frame, the right one's first: the haft it is closed
/// round, by its radius, or a thing on the arm, or nothing.
#[derive(Clone, Copy, PartialEq)]
enum InHand {
    Nothing,
    Haft(f32),
    OnArm,
}

impl InHand {
    /// THE place that says how thick what is held is: its row of the grips' table (LOOK.md
    /// 6.3), the default's 2 cm for a prop without one.
    fn of(prop: Option<usize>, on_arm: bool, grip: Option<Grip>) -> InHand {
        match prop {
            None => InHand::Nothing,
            Some(_) if on_arm => InHand::OnArm,
            Some(_) => InHand::Haft(grip.map_or(hand::HAFT, |g| g.radius)),
        }
    }

    /// What the two hands have in them, the right one's first: the right hand's prop and
    /// the off hand's as `of` has them, but a weapon whose own hand is the left (a bow) is
    /// in the left, and the second hand of what is held in two is round the haft at its
    /// point while it is on it (`second`: the player has it there).
    fn both(held: [InHand; 2], grip: Option<Grip>, second: bool) -> [InHand; 2] {
        let [main, off] = held;
        let other = match grip.and_then(|g| g.second) {
            Some(point) if second && main != InHand::Nothing => InHand::Haft(point.radius),
            _ => off,
        };
        match grip.is_some_and(|g| g.left) {
            true => [other, main],
            false => [main, other],
        }
    }

    /// How the hand is held: an empty one's shape is `empty`.
    fn shape(self, empty: HandShape) -> HandShape {
        match self {
            InHand::Nothing => empty,
            InHand::Haft(radius) => HandShape::Round { radius },
            // (By a grip or a strap behind it.)
            InHand::OnArm => HandShape::Round { radius: hand::HAFT },
        }
    }
}

/// The floor under a resting body, and where it was looked for: the place, the yaw, the side.
#[derive(Clone, Copy)]
struct Found {
    at: (Vec3, f32, bool),
    ground: Ground,
}

/// A floor further than this under or over the one a body sits on is no floor for its hand or
/// its heel: a ledge it sits at, a wall at its back.
const REST_STEP: f32 = 16.0;

/// The floor under the four things of a resting body that touch it, where it sits at `feet`
/// turned to `yaw`, drawn `size` times its model.
fn ground_under(
    bsp: &Bsp,
    fit: &Fit,
    (feet, yaw, mirrored): (Vec3, f32, bool),
    size: f32,
) -> Ground {
    let turn = glam::Quat::from_rotation_z(yaw.to_radians());
    let mut ground = Ground::LEVEL;
    for (over, mark) in ground.over.iter_mut().zip(fit.marks(mirrored)) {
        let at = feet + turn * mark * size;
        let (from, to) = (at + Vec3::Z * REST_STEP, at - Vec3::Z * REST_STEP);
        let hit = bsp.trace(Hull::Point, from, to);
        if !hit.start_solid && hit.fraction < 1.0 {
            *over = (hit.end.z - feet.z) / size;
        }
    }
    let seat = feet + turn * fit.marks(mirrored)[0] * size;
    let under = bsp.trace(
        Hull::Point,
        seat + Vec3::Z * REST_STEP,
        seat - Vec3::Z * REST_STEP,
    );
    if under.plane_normal.z > 0.5 {
        ground.normal = turn.inverse() * under.plane_normal;
    }
    ground
}

struct Official {
    key: String,
    atlas: Option<BodyAtlas>,
    asked: bool,
    used: u64,
}

#[derive(Default)]
struct Officials {
    by_slot: HashMap<usize, Official>,
}

impl Officials {
    fn know(&mut self, slot: usize, key: &str) {
        let body = Official {
            key: key.to_string(),
            atlas: None,
            asked: false,
            used: 0,
        };
        self.by_slot.insert(slot, body);
    }

    fn keep(&mut self, key: &str, atlas: BodyAtlas, frame: u64) {
        for body in self.by_slot.values_mut().filter(|b| b.key == key) {
            (body.atlas, body.used) = (Some(atlas.clone()), frame);
        }
    }

    fn ask_for(&mut self, wanted: &[Outfit]) -> Option<String> {
        let slot = wanted.iter().map(|(slot, _)| slot).find(|slot| {
            let body = self.by_slot.get(slot);
            body.is_some_and(|b| b.atlas.is_none() && !b.asked)
        })?;
        let body = self.by_slot.get_mut(slot)?;
        body.asked = true;
        Some(body.key.clone())
    }

    fn next(&self, wanted: Vec<Outfit>, frame: u64) -> Option<Outfit> {
        wanted.into_iter().rev().find(|(slot, _)| {
            let body = self.by_slot.get(slot);
            body.is_some_and(|b| b.atlas.is_some() && b.used < frame)
        })
    }

    fn atlas(&mut self, slot: usize, frame: u64) -> Option<&BodyAtlas> {
        let body = self.by_slot.get_mut(&slot)?;
        body.used = frame;
        body.atlas.as_ref()
    }

    fn forget(&mut self, frame: u64) {
        for body in self.by_slot.values_mut().filter(|b| b.atlas.is_some()) {
            if frame - body.used >= COMPOSITE_FORGET_FRAMES {
                (body.atlas, body.asked) = (None, false);
            }
        }
    }
}

/// An official avatar's atlas on the CPU for the composites (`keep_atlas`).
#[derive(Clone)]
struct BodyAtlas {
    tex_w: u16,
    tex_h: u16,
    texture: Vec<u8>,
    /// The chain's encoding (MODELS.md 5.2): what the composite is made in.
    format: TextureFormat,
}

/// A body's atlas with an outfit of patches in it, on the GPU.
struct Composite {
    slot: usize,
    seen: u64,
}

/// A body slot and the patches worn over it, in the places' order.
type Outfit = (usize, [Option<usize>; BODY_PLACES]);

/// A body of the offline crowd (`--crowd`): the native client's, for its benches and its
/// fitting rooms (WEB.md 9).
#[cfg(not(target_arch = "wasm32"))]
struct CrowdMember {
    origin: Vec3,
    yaw: f32,
    frame: u8,
    model: Option<ModelId>,
}

pub struct Avatars {
    mannequins: [usize; 4],
    tracks: HashMap<u32, Track>,
    frame: u64,
    pub cache: Option<ModelCache>,
    /// `--avatar FILE`: the own body's model, loaded from a local file.
    own_slot: Option<usize>,
    #[cfg(not(target_arch = "wasm32"))]
    crowd: Vec<CrowdMember>,
    pinned: Option<ModelId>,
    pub draws: Vec<CharacterDraw>,
    /// How the own body and the others give way to a near eye this frame (MODES.md 14.3):
    /// whole in the first person.
    pub veils: (Veil, Veil),
    /// The other bodies that stand before the own one, by key: the share of each that is
    /// drawn (MODES.md 14.3).
    pub thinned: HashMap<u32, f32>,
    /// The feet of every body pushed this frame: where the frame lays their shadows
    /// (LOOK.md 14).
    pub shadows: Vec<(Vec3, f32)>,
    /// How large a body is drawn this frame against its model (`scaled`): a boss's
    /// (CONTENT.md 3.2). Told every frame like `acts`; nobody else is in it.
    pub scales: HashMap<u32, f32>,
    /// Bodies drawn with their model (not the mannequin) in the last frame.
    pub with_model: usize,
    /// A prop every member of the offline crowd holds (`--crowd-prop`): the armed town
    /// of the look gate (LOOK.md 8).
    #[cfg(not(target_arch = "wasm32"))]
    pub crowd_prop: Option<usize>,
    /// And in its left hand (`--off`).
    #[cfg(not(target_arch = "wasm32"))]
    pub crowd_off: Option<usize>,
    /// `--crowd-props`, `--crowd-offs`: what each member holds, by its place in the row;
    /// an outer `None` (and a member past the list) holds `crowd_prop` and `crowd_off`.
    pub crowd_props: Vec<Option<Option<usize>>>,
    pub crowd_offs: Vec<Option<Option<usize>>>,
    /// `--crowd-looks`, `--crowd-scales`: the look each member is (for a play row of its
    /// own) and how large it is drawn, by its place in the row.
    pub crowd_looks: Vec<String>,
    pub crowd_scales: Vec<f32>,
    /// And on its body (`--worn`): the overlay and what it covers.
    #[cfg(not(target_arch = "wasm32"))]
    pub crowd_worn: Vec<(usize, u32)>,
    /// And painted on it (`--worn` with a patch armour): patch ids.
    #[cfg(not(target_arch = "wasm32"))]
    pub crowd_patches: Vec<usize>,
    /// And the prop on its back instead of in its fist (`--sheathed`, LOOK.md 6.7).
    #[cfg(not(target_arch = "wasm32"))]
    pub crowd_sheathed: bool,
    /// The props that hang flat on the back when sheathed (LOOK.md 6.7): the shields,
    /// marked by whoever puts a prop in a slot (the app, from the manifest's kind).
    pub flat: HashSet<usize>,
    /// The hands' shapes solved so far (MODELS.md 9.2).
    closed: hand::Solved,
    /// What stands in for each frame (CONTENT.md 3.2, `Manifest::stand_in`), once loaded:
    /// a body that names no look (a creature, a stall's keeper) wears it, and is the
    /// mannequin only until then.
    officials: [Option<usize>; 4],
    /// And by body (BODIES.md 3.1, an index into the pack's bodies): a body of one wears
    /// its own before its frame's.
    body_officials: HashMap<u16, usize>,
    /// The official avatars on the GPU, by slot (`add_body`).
    bodies: Officials,
    /// The slots of the looks that are things (a creature's `rigid`): the animator leaves
    /// them standing as they were made (MODELS.md 9.1).
    rigid: std::collections::HashSet<usize>,
    /// The cloth patches the content has loaded (`add_patch`), by id.
    patches: Vec<Patch>,
    /// The dressed bodies on the GPU, by body slot and outfit.
    composites: HashMap<Outfit, Composite>,
    /// Outfits asked for this frame and not yet made: one is made a frame (`end_frame`).
    wanted: Vec<Outfit>,
    /// Composites made, and the milliseconds they took, for the report.
    pub composited: u32,
    pub composite_ms: f32,
    /// The clips of the shared animation set (MODELS.md 9.1), once the bundle's are here:
    /// without them every stance is its procedural pose.
    pub clips: Option<ClipSet>,
    /// The key of the prop in a slot of the character renderer, told by whoever put it
    /// there: what a body's hold is read from (`anims.toml` `[holds]`).
    pub prop_keys: HashMap<usize, String>,
    /// The times of the ability a body is acting this frame, by the body's key: told while
    /// the scene is built (the zone's `acting`, the own prediction), forgotten when the
    /// frame ends. A clip's parts are stretched to them.
    /// With them the ability's key: a row of its own in the set wins over the hold's.
    pub acts: HashMap<u32, (Act, Option<String>)>,
    /// `--crowd-act W,A,R[,KEY]`: the times (and the ability) of the blow or the cast the
    /// shown crowd acts, in place of a sword's.
    pub crowd_act: Option<(Act, Option<String>)>,
    /// `--crowd-state NAME[,LAG]`: what the offline crowd plays instead of its round of
    /// stances, each member `LAG` seconds ahead of the one before it (CONTENT.md 9).
    pub crowd_show: Option<(String, f32)>,
    /// `--crowd-fx KINDS`: the offline crowd fights, by the frame's number, and draws these
    /// kinds of its effects (LOOK.md 13.6).
    #[cfg(not(target_arch = "wasm32"))]
    fight: Option<crate::fx::crowd::CrowdFight>,
    /// When each frame's effects were made, while a kind of the fight begins late
    /// (`--crowd-fx KIND@N`): what the first frame it is drawn in costs (`first_frame_ms`).
    #[cfg(not(target_arch = "wasm32"))]
    made_at: Vec<(u64, web_time::Instant)>,
    /// What the frames' effects came to (LOOK.md 13.6): over the run (the `bench:` line)
    /// and since the last `--report` line.
    pub fx_drawn: crate::fx::Tally,
    pub fx_reported: crate::fx::Tally,
    /// On land (WORLD.md 8) a body is lit by the sun and the dome on level ground, where
    /// a map gives it the lightmap under its feet.
    pub land_light: Option<[f32; 3]>,
    /// The share of a body that is drawn this frame, by its key, where it is not all of
    /// it: one that has just come into what a zone on land sends, or has just gone out of
    /// it, dissolves (`land::Edge`). Whoever stages the frame says.
    pub shown: HashMap<u32, f32>,
}

/// The ambient light at a body's feet.
pub fn light_at(bsp: &Bsp, origin: Vec3) -> [f32; 3] {
    match bsp.light_point(origin, origin - Vec3::Z * 512.0) {
        Some(l) => l.map(|c| (c * LIGHT_SCALE).clamp(MIN_LIGHT, MAX_LIGHT)),
        None => [1.0; 3],
    }
}

impl Avatars {
    /// Build the mannequins, open the cache and place the crowd: on the map, or on `land`
    /// where the client stands on one (its ground; the map is then the land's bare one).
    pub fn new(
        gpu: &Gpu,
        characters: &mut Characters,
        opts: &Options,
        bsp: &Bsp,
        land: Option<&dyn CollisionWorld>,
        source: Option<Source>,
    ) -> Result<Avatars, Error> {
        let texture = mannequin::mannequin_texture();
        let mannequins = rig::FRAMES.map(|frame| {
            characters.add_mesh(
                gpu,
                &mannequin::build(frame, &Shape::MANNEQUIN),
                MANNEQUIN_TEXTURE_SIZE,
                &texture,
            )
        });
        #[cfg(not(target_arch = "wasm32"))]
        let own_slot = match &opts.avatar {
            Some(path) => {
                let bytes =
                    std::fs::read(path).map_err(|e| format!("reading {}: {e}", path.display()))?;
                let model = Model::decode(&bytes)
                    .map_err(|e| format!("{} is not an ingested model: {e}", path.display()))?;
                log::info!(
                    "avatar {}: {} triangles, {}x{} atlas",
                    path.display(),
                    model.triangles(),
                    model.tex_w,
                    model.tex_h
                );
                Some(characters.add_model(gpu, &model))
            }
            None => None,
        };
        #[cfg(target_arch = "wasm32")]
        let own_slot = None;
        // The crowd's models come from a directory; online, from the hub.
        #[cfg(not(target_arch = "wasm32"))]
        let (source, crowd_ids) = match (&opts.crowd_dir, source) {
            (Some(dir), _) if opts.crowd > 0 => {
                let (src, ids) =
                    DirSource::scan(dir).map_err(|e| format!("scanning {}: {e}", dir.display()))?;
                if ids.is_empty() {
                    return Err(format!("no .gmm files in {}", dir.display()).into());
                }
                let src: Source = std::sync::Arc::new(src);
                (Some(src), ids)
            }
            (_, source) => (source, Vec::new()),
        };
        #[cfg(not(target_arch = "wasm32"))]
        let cache = if source.is_some() {
            let dir = opts.cache_dir.clone().unwrap_or_else(default_cache_dir);
            let cache = ModelCache::new(
                &dir,
                opts.cache_mb * 1024 * 1024,
                opts.vram_mb as usize * 1024 * 1024,
                source,
                gpu.wanted,
            )
            .map_err(|e| format!("opening the model cache {}: {e}", dir.display()))?;
            log::info!(
                "model cache {}: {:.1} of {} MiB on disk",
                dir.display(),
                cache.loader.disk.total() as f64 / 1048576.0,
                cache.loader.disk.cap() / 1048576
            );
            Some(cache)
        } else {
            None
        };
        // The browser's store opens in the background (WEB.md 4).
        #[cfg(target_arch = "wasm32")]
        let cache = source.map(|source| {
            ModelCache::with_loader(
                crate::cache::Loader::new(opts.cache_mb * 1024 * 1024, Some(source), gpu.wanted),
                opts.vram_mb as usize * 1024 * 1024,
            )
        });
        // (Only the crowd stands on the map here, and a browser has none.)
        #[cfg(target_arch = "wasm32")]
        let _ = (bsp, land);
        // On a land the crowd stands on its ground, before `--crowd-at` or the body's start
        // (`--start`): a land's bare map has no floor (WORLD.md 8, 2026-12-27).
        #[cfg(not(target_arch = "wasm32"))]
        let (ground, start): (&dyn CollisionWorld, _) = match land {
            Some(land) => {
                let at = opts.start.map(|[x, y, z, yaw]| (Vec3::new(x, y, z), yaw));
                (land, opts.crowd_at.or(at).or_else(|| bsp.player_start()))
            }
            None => (bsp, opts.crowd_at.or_else(|| bsp.player_start())),
        };
        #[cfg(not(target_arch = "wasm32"))]
        let crowd = place_crowd(
            ground,
            opts.crowd,
            opts.crowd_turn,
            start,
            opts.crowd_only,
            &crowd_ids,
            // A crowd with somebody drawn larger stands as much farther apart.
            48.0 * opts.crowd_scales.iter().copied().fold(1.0, f32::max),
        );
        #[cfg(not(target_arch = "wasm32"))]
        if !crowd.is_empty() {
            log::info!(
                "crowd: {} bodies, {} distinct models",
                crowd.len(),
                crowd_ids.len().min(crowd.len())
            );
        }
        Ok(Avatars {
            mannequins,
            tracks: HashMap::new(),
            frame: 0,
            cache,
            own_slot,
            #[cfg(not(target_arch = "wasm32"))]
            crowd,
            pinned: None,
            draws: Vec::new(),
            veils: (Veil::NONE, Veil::NONE),
            thinned: HashMap::new(),
            shadows: Vec::new(),
            scales: HashMap::new(),
            with_model: 0,
            #[cfg(not(target_arch = "wasm32"))]
            crowd_prop: None,
            #[cfg(not(target_arch = "wasm32"))]
            crowd_off: None,
            crowd_props: Vec::new(),
            crowd_offs: Vec::new(),
            crowd_looks: opts.crowd_looks.clone(),
            crowd_scales: opts.crowd_scales.clone(),
            #[cfg(not(target_arch = "wasm32"))]
            crowd_worn: Vec::new(),
            #[cfg(not(target_arch = "wasm32"))]
            crowd_patches: Vec::new(),
            #[cfg(not(target_arch = "wasm32"))]
            crowd_sheathed: false,
            flat: HashSet::new(),
            closed: hand::Solved::default(),
            officials: [None; 4],
            body_officials: HashMap::new(),
            bodies: Officials::default(),
            rigid: Default::default(),
            patches: Vec::new(),
            composites: HashMap::new(),
            wanted: Vec::new(),
            composited: 0,
            composite_ms: 0.0,
            clips: None,
            prop_keys: HashMap::new(),
            acts: HashMap::new(),
            crowd_act: opts.crowd_act.clone(),
            crowd_show: opts.crowd_state.clone(),
            // The crowd's fight draws by the bundle's recipes, as an online frame does
            // (LOOK.md 13.6, 13.14): the manifest is read here, the fight being the offline
            // client's own.
            #[cfg(not(target_arch = "wasm32"))]
            fight: opts.crowd_fx.clone().map(|kinds| {
                let dir = crate::install_root()
                    .join(&opts.assets)
                    .join(crate::content::DIR);
                let manifest = std::fs::read(dir.join("manifest.gmc"))
                    .ok()
                    .and_then(|bytes| gm_model::manifest::Manifest::decode(&bytes).ok());
                if manifest.is_none() {
                    log::warn!(
                        "--crowd-fx: no manifest in {}: no recipe, no effect",
                        dir.display()
                    );
                }
                let book = crate::fx::recipes::Book::new(manifest.as_ref(), None);
                crate::fx::crowd::CrowdFight::new(kinds, book)
            }),
            #[cfg(not(target_arch = "wasm32"))]
            made_at: Vec::new(),
            fx_drawn: Default::default(),
            fx_reported: Default::default(),
            land_light: None,
            shown: HashMap::new(),
        })
    }

    /// The frame's effects are made (LOOK.md 13.6): the offline crowd's fight goes in after
    /// everything else, the shadows under it, and the whole is counted, once a frame number
    /// (frame `n`: the bench's frames, which do not move while its crowd's models load).
    pub fn effects_made(&mut self, n: u64, fx: &mut crate::fx::FxMesh) {
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(fight) = &self.fight {
            fx.verts.extend_from_slice(&fight.mesh().verts);
            if fight.kinds.first().is_some() && self.made_at.last().is_none_or(|m| m.0 != n) {
                self.made_at.push((n, web_time::Instant::now()));
            }
        }
        self.fx_drawn.count(n, fx);
        self.fx_reported.count(n, fx);
    }

    /// The first frame a late kind of the fight is drawn in (`--crowd-fx KIND@N`): its
    /// number, its milliseconds from its effects made to the next frame's (its drawing, the
    /// wait for the GPU, the next frame's work up to there), and the middle of the 30 frames
    /// after it measured alike. What a kind's first frame costs, on the bench line.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn first_frame_ms(&self) -> Option<(u64, f32, f32)> {
        let first = self.fight.as_ref()?.kinds.first()?;
        let at = &self.made_at;
        let ms = |i: usize| Some((at.get(i + 1)?.1 - at.get(i)?.1).as_secs_f32() * 1000.0);
        let i = at.iter().position(|m| m.0 == first)?;
        let mut after: Vec<f32> = (i + 1..i + 31).filter_map(ms).collect();
        after.sort_by(f32::total_cmp);
        Some((first, ms(i)?, *after.get(after.len() / 2)?))
    }

    /// The kinds the offline crowd's fight draws (`--crowd-fx`), as the flag names them;
    /// `off` without the flag.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn crowd_fx(&self) -> String {
        self.fight
            .as_ref()
            .map_or_else(|| "off".to_string(), |f| f.kinds.names())
    }

    /// The points of the pose the body `key` is drawn in this frame (LOOK.md 13.14): for each
    /// of `defs` (which hand's prop it is of, and where in the prop's own space; the first
    /// two are the palms: the `prop_l` and `prop_r` pivots themselves) its place in the
    /// world. None for a body not drawn this frame, or drawn as a mannequin of segments.
    pub fn points(
        &self,
        key: u32,
        characters: &Characters,
        defs: &[(bool, Vec3)],
    ) -> Option<Vec<Vec3>> {
        let posed = self.tracks.get(&key)?.posed?;
        let info = characters.info(posed.slot);
        let info = info.filter(|_| posed.frame == self.frame)?;
        let (world, sheathed, grips) = (posed.world, posed.on_back, posed.grips);
        let skin = gm_model::skin_matrices(&info.pivots, info.mask, &posed.pose);
        let hand = |left: bool| match (left, sheathed) {
            (left, false) => in_hand(info, &skin, grips[left as usize], left),
            (false, true) => {
                gm_model::pose::prop_attach_back(&info.pivots, &skin) * back_turn(grips[0])
            }
            (true, true) => {
                gm_model::pose::prop_attach_back_left(&info.pivots, &skin) * back_turn(grips[1])
            }
        };
        let palm = |bone: usize| world * skin[bone] * Mat4::from_translation(info.pivots[bone]);
        let (right, left) = (world * hand(false), world * hand(true));
        let points = defs.iter().enumerate().map(|(i, (of_left, at))| match i {
            0 => palm(rig::bone::PROP_L).transform_point3(Vec3::ZERO),
            1 => palm(rig::bone::PROP_R).transform_point3(Vec3::ZERO),
            _ if *of_left => left.transform_point3(*at),
            _ => right.transform_point3(*at),
        });
        Some(points.collect())
    }

    /// What a body's right hand holds, as motion reads it (MODELS.md 9.1): nothing when
    /// the hand is empty or the weapon rests on the back.
    fn hold_of(&self, prop: Option<usize>, sheathed: bool) -> u8 {
        match (prop, sheathed, &self.clips) {
            (Some(slot), false, Some(set)) => self
                .prop_keys
                .get(&slot)
                .map_or(hold::OTHER, |key| set.hold_of(key)),
            (Some(_), false, None) => hold::OTHER,
            _ => hold::EMPTY,
        }
    }

    /// The grip's row of what a hand holds (LOOK.md 6.3): none for an empty hand, a prop
    /// of no hold, or a set without the table.
    fn grip_of(&self, prop: Option<usize>) -> Option<Grip> {
        let key = self.prop_keys.get(&prop?)?;
        self.clips.as_ref()?.grip_of(key).copied()
    }

    /// A body is drawn `by` times its model's size this frame (a boss's `scale`).
    pub fn scaled(&mut self, body: u32, by: f32) {
        if by != 1.0 {
            self.scales.insert(body, by);
        }
    }

    /// A body acts an ability this frame (MODELS.md 9.1): its times, as the server's
    /// ticks give them, and its key.
    pub fn acting(&mut self, body: u32, act: Act, ability: Option<&str>) {
        self.acts.insert(body, (act, ability.map(str::to_string)));
    }

    /// A blow landed on a body or was landed by it (FEEL.md 3.6): its pose is held for
    /// `secs` from this frame, in the picture alone. A body not drawn yet holds nothing.
    pub fn hold(&mut self, body: u32, secs: f32) {
        if let Some(t) = self.tracks.get_mut(&body) {
            t.animator.hold(secs);
        }
    }

    /// A blow's word is shown on a body (FEEL.md 3.6): it flinches, `heavy` or not, with the
    /// set's clips (`gm_model::anim::FLINCH`, `FLINCH_HEAVY`), over whatever it is doing.
    pub fn flinch(&mut self, body: u32, heavy: bool) {
        if let Some(t) = self.tracks.get_mut(&body) {
            t.animator.flinch(self.clips.as_ref(), heavy);
        }
    }

    pub fn add_body(
        &mut self,
        gpu: &Gpu,
        characters: &mut Characters,
        (key, rigid): (&str, bool),
        model: &Model,
    ) -> usize {
        let slot = characters.add_model(gpu, model);
        self.bodies.know(slot, key);
        if rigid {
            self.rigid.insert(slot);
        }
        slot
    }

    /// An official avatar's atlas, kept on the CPU (LOOK.md 6.6): the patches baked for
    /// `key` are laid into a copy of it when a body wears them.
    pub fn keep_atlas(&mut self, key: &str, model: &Model) {
        let atlas = BodyAtlas {
            tex_w: model.tex_w,
            tex_h: model.tex_h,
            texture: model.texture.clone(),
            format: model.texture_format,
        };
        self.bodies.keep(key, atlas, self.frame);
    }

    /// A cloth patch the content loaded: its id in the registry (`Body.patches`).
    pub fn add_patch(&mut self, patch: Patch) -> usize {
        self.patches.push(patch);
        self.patches.len() - 1
    }

    /// The slot to draw a body in: its own, or, dressed in patches baked for it, the
    /// composite of the two when it is on the GPU (asked for otherwise, and made at the end
    /// of a frame; the body stands in its plain atlas until then).
    fn dressed(&mut self, slot: usize, patches: &[Option<usize>; BODY_PLACES]) -> usize {
        let Some(body) = self.bodies.by_slot.get(&slot) else {
            return slot;
        };
        let mut outfit = [None; BODY_PLACES];
        for (o, p) in outfit.iter_mut().zip(patches) {
            *o = p.filter(|i| self.patches.get(*i).is_some_and(|p| p.body == body.key));
        }
        if outfit.iter().all(Option::is_none) {
            return slot;
        }
        let key = (slot, outfit);
        if let Some(c) = self.composites.get_mut(&key) {
            c.seen = self.frame;
            return c.slot;
        }
        if !self.wanted.contains(&key) {
            self.wanted.push(key);
        }
        slot
    }

    /// Make one of the composites asked for this frame (LOOK.md 6.6): the body's atlas
    /// with the outfit's patches laid in, the legs first and the chest last so that the
    /// jerkin's hem lies over the waistband, on the GPU as a slot of its own.
    fn make_composite(&mut self, gpu: &Gpu, characters: &mut Characters) {
        let wanted = std::mem::take(&mut self.wanted);
        let Some(key) = self.bodies.next(wanted, self.frame) else {
            return;
        };
        let (slot, outfit) = key;
        let Some(body) = self.bodies.atlas(slot, self.frame) else {
            return;
        };
        let start = web_time::Instant::now();
        let mut texture = body.texture.clone();
        let worn: Vec<&Patch> = outfit
            .iter()
            .rev()
            .flatten()
            .filter_map(|i| self.patches.get(*i))
            .collect();
        patch::composite_in(&mut texture, body.tex_w, body.tex_h, &worn, body.format);
        if let Some(made) =
            characters.add_composite(gpu, slot, body.tex_w, body.tex_h, &texture, body.format)
        {
            let ms = start.elapsed().as_secs_f32() * 1000.0;
            self.composited += 1;
            self.composite_ms += ms;
            log::info!(
                "dressed body {slot} in {} patches: {ms:.1} ms, slot {made}",
                worn.len()
            );
            self.composites.insert(
                key,
                Composite {
                    slot: made,
                    seen: self.frame,
                },
            );
        }
    }

    /// What stands in for a frame, on the GPU (or not there).
    pub fn set_official(&mut self, frame: u8, slot: Option<usize>) {
        if let Some(cell) = self.officials.get_mut(frame as usize) {
            *cell = slot;
        }
    }

    /// The official avatar of a body (BODIES.md 3.1), on the GPU (or not there).
    pub fn set_body_official(&mut self, body: u16, slot: Option<usize>) {
        match slot {
            Some(slot) => {
                self.body_officials.insert(body, slot);
            }
            None => {
                self.body_officials.remove(&body);
            }
        }
    }

    /// The official look a body wears (CONTENT.md 3.2): the one its row names, else its
    /// body's, else what stands in for its frame.
    fn official(&self, body: &Body) -> Option<usize> {
        body.named
            .or_else(|| self.body_officials.get(&body.body?).copied())
            .or(self.officials[(body.frame as usize).min(3)])
    }

    pub fn begin_frame(&mut self) {
        self.frame += 1;
        self.draws.clear();
        self.shadows.clear();
        self.veils = (Veil::NONE, Veil::NONE);
        self.thinned.clear();
        self.with_model = 0;
    }

    /// Add one body: its character draw, and its markers to `boxes`.
    pub fn push(
        &mut self,
        body: &Body,
        dt: f32,
        bsp: &Bsp,
        characters: &Characters,
        boxes: &mut Vec<EntityDraw>,
    ) {
        let frame = (body.frame as usize).min(3);
        let model_slot = if body.key == OWN && self.own_slot.is_some() {
            self.own_slot
        } else {
            match (&mut self.cache, &body.model) {
                (Some(cache), Some(id)) => cache.want(id, body.distance),
                _ => None,
            }
        };
        let (slot, mut tint) = match model_slot {
            Some(slot) => {
                self.with_model += 1;
                (slot, [1.0; 3])
            }
            None => match self.official(body) {
                // The official look is untinted, and so is the cloth it wears (LOOK.md
                // 6.6); the mannequin is one grey (no armour class since GEAR.md 12).
                Some(slot) => (self.dressed(slot, &body.patches), [1.0; 3]),
                None => (self.mannequins[frame], MANNEQUIN_TINT),
            },
        };
        // Auras: a staggered or rooted body darkens, a hasted one brightens.
        let has = |s: Status| body.status & (1 << s.index()) != 0;
        if has(Status::Stagger) || has(Status::Root) {
            tint = tint.map(|c| c * 0.5);
        } else if has(Status::Taunt) {
            // Seeing red: a taunted body is flushed (LOOK.md 13).
            tint = [tint[0] * 1.3, tint[1] * 0.6, tint[2] * 0.55];
        } else if has(Status::Haste) {
            tint = tint.map(|c| c * 1.35);
        }
        // A hit lights the body for a moment.
        if body.lit > 0.0 {
            tint = tint.map(|c| c + (2.2 - c) * body.lit.min(1.0));
        }
        let hips_z = characters.info(slot).map_or(29.0, |i| i.hips_z());
        let grips = [self.grip_of(body.prop), self.grip_of(body.off)];
        let mut motion = Motion {
            clips: self.clips.as_ref(),
            hold: self.hold_of(body.prop, body.sheathed),
            off: self.hold_of(body.off, body.sheathed),
            act: self.acts.get(&body.key).map(|a| a.0),
            ability: self.acts.get(&body.key).and_then(|a| a.1.as_deref()),
            // The look the zone named (a row of its own: a smith's idle); offline, the
            // crowd's (`--crowd-looks`).
            look: body
                .named
                .and_then(|slot| self.bodies.by_slot.get(&slot))
                .map(|b| b.key.as_str())
                .or_else(|| {
                    self.crowd_looks
                        .get(body.key as usize)
                        .map(String::as_str)
                        .filter(|k| !k.is_empty())
                }),
            rigid: body.named.is_some_and(|slot| self.rigid.contains(&slot)),
            // What the hands hold is held as its rows say, on this body's own arms.
            held: characters.info(slot).map(|i| Held {
                rig: rig_of(i),
                right: grips[0].as_ref(),
                off: grips[1].as_ref(),
            }),
        };
        let track = self.tracks.entry(body.key).or_insert_with(|| Track {
            animator: Animator::new(body.anim),
            last: body.origin,
            seen: 0,
            rest: Rest::first(body.anim),
            ground: None,
            posed: None,
            hands: Shapes::default(),
        });
        // A jump of more than a few metres is a respawn or a teleport, not a stride.
        let mut moved = body.origin - track.last;
        if moved.length() > 96.0 {
            moved = Vec3::ZERO;
        }
        track.last = body.origin;
        track.seen = self.frame;
        // The resting pose is solved for the body it is drawn on (LOOK.md 13.15); a clip the
        // set has for the stance goes before it, as before every procedural pose.
        let clip = motion
            .clips
            .and_then(|set| set.play(anim::SIT, motion.hold, None, motion.look, None));
        let fit = characters
            .info(slot)
            .and_then(|i| i.fit)
            .filter(|_| track.rest.drawn(body.anim) && !motion.rigid)
            .filter(|_| clip.is_none());
        let stance = fit.map_or(body.anim, |_| Rest::under(body.anim));
        // (On the ground the hands are the resting pose's, and what they held is on the back;
        // out of a fight it is there too.)
        motion.held = motion.held.filter(|_| fit.is_none() && !body.sheathed);
        let mut pose = track.animator.advance_motion(
            stance,
            body.crouched && !anim::sits(body.anim),
            dt,
            moved,
            body.pitch,
            hips_z,
            0.0,
            &motion,
        );
        crate::trace::drawn(body, &track.animator);
        let feet = body.origin + Vec3::Z * Hull::Player.mins().z;
        // A boss is drawn larger about its feet (CONTENT.md 3.2): the body, what it wears
        // and what it holds, and its shadow.
        let size = self.scales.get(&body.key).copied().unwrap_or(1.0);
        // A shield stays on the left arm (below): that arm lies on the knee, as everybody's
        // does, and the free right hand is the one leaned on (what it held is on the back).
        let on_arm = body.off.is_some_and(|s| self.flat.contains(&s));
        let sits = fit.map(|fit| {
            let at = (feet, body.yaw, false);
            let found = track.ground.filter(|f| {
                let turned = (f.at.1 - at.1 + 180.0).rem_euclid(360.0) - 180.0;
                (f.at.0 - at.0).length() < 0.5 && turned.abs() < 1.0 && f.at.2 == at.2
            });
            let found = found.unwrap_or_else(|| Found {
                at,
                ground: ground_under(bsp, &fit, at, size),
            });
            track.ground = Some(found);
            // Each breathes in its own time, by its place among the entities.
            let seed = (body.key % 97) as f32 * 7.3;
            let nod =
                glam::Quat::from_rotation_y((body.pitch * 0.3).clamp(-15.0, 15.0).to_radians());
            track.rest.lay(body.anim, dt, &mut pose, |u, t| {
                let way = rest::Way::with_shield(on_arm);
                let mut p = fit.resting(u, t, seed, way, &found.ground);
                p.rot[rig::bone::HEAD] = nod * p.rot[rig::bone::HEAD];
                p
            });
            found.ground
        });
        // (The kneel holds its weapon as a standing body does.)
        let sits = sits.filter(|_| body.anim != anim::KNEEL);
        let world = Mat4::from_translation(feet)
            * Mat4::from_rotation_z(body.yaw.to_radians())
            * Mat4::from_scale(Vec3::splat(size));
        let light = light_at(bsp, body.origin);
        let light = self.land_light.unwrap_or(light);
        let veil = if body.key == OWN {
            self.veils.0
        } else {
            let thinned = self.thinned.get(&body.key).copied().unwrap_or(1.0);
            Veil {
                drawn: self.veils.1.drawn.min(thinned),
                ..self.veils.1
            }
        };
        let veil = match self.shown.get(&body.key) {
            Some(&share) => Veil {
                drawn: veil.drawn * share,
                ..veil
            },
            None => veil,
        };
        // (What it holds rests on its back while it sits, too: the hands are the pose's.)
        let on_back = body.sheathed || (sits.is_some() && track.rest.down());
        // How its hands are closed (MODELS.md 9.2), over whatever made the pose: round what
        // they hold; flat on the ground and the knee; a fist where an empty hand strikes.
        let in_hands = [
            InHand::of(body.prop.filter(|_| !on_back), false, grips[0]),
            InHand::of(body.off.filter(|_| !on_back || on_arm), on_arm, grips[1]),
        ];
        let second = motion.held.is_some() && track.animator.second_on();
        let in_hands = InHand::both(in_hands, grips[0], second);
        let empty = match body.anim {
            _ if on_back && sits.is_some() => HandShape::Open,
            anim::WINDUP | anim::SWING | anim::RECOVER if motion.hold == hold::EMPTY => {
                HandShape::Fist
            }
            _ => HandShape::Relaxed,
        };
        if let Some(hands) = characters.info(slot).and_then(|i| i.hands.as_ref()) {
            let shapes = in_hands.map(|h| h.shape(empty));
            (track.hands).lay(&mut self.closed, hands, shapes, dt, &mut pose);
        }
        track.posed = Some(Posed {
            frame: self.frame,
            slot,
            pose,
            world,
            on_back,
            grips,
        });
        self.shadows.push((feet, size));
        // What it holds, in its right hand: the prop's own draw, placed by the wearer's
        // skinning matrix of `prop_r` at that bone's pivot (LOOK.md 6.3); out of a fight
        // on its back, at `prop_back` with the sheath's grip (LOOK.md 6.7).
        if let Some(info) = characters.info(slot)
            && (body.prop.is_some() || body.off.is_some())
        {
            let skin = gm_model::skin_matrices(&info.pivots, info.mask, &pose);
            let reach = |slot: Option<usize>| {
                let held = slot.and_then(|s| characters.info(s));
                held.map_or((Vec3::ZERO, Vec3::ZERO), |i| i.reach)
            };
            // (A gunman's is never sheathed, a fighter's not for ten seconds: on the ground
            // the hands are the pose's.)
            let sheathed = body.sheathed || (sits.is_some() && track.rest.down());
            let right = if sheathed && let Some(ground) = &sits {
                rest::attach_back(&info.pivots, &skin, reach(body.prop), false, ground)
            } else if sheathed {
                gm_model::pose::prop_attach_back(&info.pivots, &skin)
            } else {
                in_hand(info, &skin, grips[0], false)
            };
            let right = match sheathed {
                true => right * back_turn(grips[0]),
                false => right,
            };
            // And the off hand's (LOOK.md 6.5): a shield on `prop_l` with the left grip;
            // sheathed, over the left shoulder crossing the right hand's. A shield and a
            // focus (`flat`) stay on the arm, which hangs at the side out of a fight
            // (LOOK.md 6.7, 2026-12-24: flat on the back a shield was all the camera
            // behind a Soldier saw of him).
            let left = if sheathed
                && !on_arm
                && let Some(ground) = &sits
            {
                rest::attach_back(&info.pivots, &skin, reach(body.off), true, ground)
            } else if sheathed && !on_arm {
                gm_model::pose::prop_attach_back_left(&info.pivots, &skin)
            } else {
                in_hand(info, &skin, grips[1], true)
            };
            let left = match sheathed && !on_arm {
                true => left * back_turn(grips[1]),
                false => left,
            };
            for (held, attach) in [(body.prop, right), (body.off, left)] {
                let Some(held) = held else { continue };
                self.draws.push(CharacterDraw {
                    slot: held,
                    world,
                    pose: Pose::default(),
                    tint: [1.0; 3],
                    light,
                    attach: Some(attach),
                    hide: 0,
                    veil,
                });
            }
        }
        // What it wears (LOOK.md 6.6, EQUIPMENT.md 5.2): the overlays, posed as the body
        // is, over the body with the covered parts left out. A body drawn with its model
        // or the official look hides them; the mannequin shows the overlays over its
        // segments as it is.
        let dressed = characters.info(slot).is_some();
        let any = dressed && body.worn.iter().any(|w| w.is_some());
        self.draws.push(CharacterDraw {
            slot,
            world,
            pose,
            tint,
            light,
            attach: None,
            hide: if any { body.hide } else { 0 },
            veil,
        });
        if dressed {
            for overlay in body.worn.iter().flatten() {
                self.draws.push(CharacterDraw {
                    slot: *overlay,
                    world,
                    pose,
                    tint,
                    light,
                    attach: None,
                    hide: 0,
                    veil,
                });
            }
        }
        // The marks round a body (its aspects' ring, its name) are the frame's: the
        // effects and the HUD draw them (LOOK.md 13); nothing solid stands for them.
        let _ = (feet, boxes);
    }

    /// The view model (LOOK.md 6.4): the held prop drawn in view space, at the bottom
    /// right of the frame, its business end along the look, bobbing with `stride` (in
    /// strides) and kicked back by `kick` (1 at a launch, decaying to 0).
    #[allow(clippy::too_many_arguments)]
    #[allow(clippy::too_many_arguments)]
    pub fn view_model(
        &mut self,
        slot: usize,
        fit: Mat4,
        eye: Vec3,
        yaw: f32,
        pitch: f32,
        stride: f32,
        kick: f32,
        swing: f32,
        reload: f32,
        light: [f32; 3],
    ) {
        let (sy, cy) = yaw.to_radians().sin_cos();
        let (sp, cp) = pitch.to_radians().sin_cos();
        let forward = Vec3::new(cp * cy, cp * sy, -sp);
        let right = Vec3::new(sy, -cy, 0.0);
        let up = right.cross(forward).normalize_or(Vec3::Z);
        // A hand's width to the right, a little under the eye, half a metre out; the bob is
        // a figure of eight a stride long; the kick pulls it back and tips it up.
        let bob = Vec3::new(
            (stride * std::f32::consts::TAU).sin() * 0.6,
            0.0,
            (stride * 2.0 * std::f32::consts::TAU).sin() * 0.4,
        );
        // A swing carries it across the view (LOOK.md 13): drawn back to the right in the
        // windup (`swing` under 0), cut across to the left (over 0).
        // (Twice as far out as the hand is, so that it takes a corner of the view and
        // not half of it: a view model is seen, the fight is looked at.)
        // The reload (MODES.md 3.2, LOOK.md 6.4): the weapon is brought down and rolled
        // over to the left to be worked, with the off hand's bob at it, and raised again
        // at the end; `reload` is how far along it is, 0 when none.
        let working = if reload > 0.0 {
            let ease = |x: f32| x * x * (3.0 - 2.0 * x);
            ease((reload / 0.22).min(1.0)) * ease(((1.0 - reload) / 0.22).min(1.0))
        } else {
            0.0
        };
        let busy = working * (reload * 9.0 * std::f32::consts::TAU).sin();
        let at = eye
            + forward * (26.0 - kick * 4.0 + swing.max(0.0) * 4.0 - working * 3.0)
            + right * (11.0 + bob.x - swing * 14.0 - working * 3.0)
            + up * (-10.0 + bob.z + swing.abs() * 2.0 - working * 4.5 + busy * 0.6);
        // The prop's +X along the look (its +Y to the left, +Z up), then, in its own
        // frame, tipped up by the kick and turned a little inward.
        let basis = Mat4::from_cols(
            forward.extend(0.0),
            (-right).extend(0.0),
            up.extend(0.0),
            at.extend(1.0),
        );
        let tip = Mat4::from_rotation_y((-(4.0 + kick * 14.0f32) + working * 24.0).to_radians());
        let inward = Mat4::from_rotation_z((8.0f32 + swing * 62.0 + working * 18.0).to_radians())
            * Mat4::from_rotation_x((swing * -35.0f32 - working * 40.0 + busy * 3.0).to_radians());
        self.draws.push(CharacterDraw {
            slot,
            world: Mat4::IDENTITY,
            pose: Pose::default(),
            tint: [1.0; 3],
            light,
            attach: Some(basis * inward * tip * fit),
            hide: 0,
            veil: Veil::NONE,
        });
    }

    /// The paperdoll (LOOK.md 5): one body's draws on their own, in model space at the
    /// origin (its `yaw` turns it), lit flat, with its prop, animated like any other.
    pub fn doll(
        &mut self,
        body: &Body,
        dt: f32,
        bsp: &Bsp,
        characters: &Characters,
    ) -> Vec<CharacterDraw> {
        let kept = std::mem::take(&mut self.draws);
        let mut boxes = Vec::new();
        self.push(body, dt, bsp, characters, &mut boxes);
        let mut draws = std::mem::replace(&mut self.draws, kept);
        for d in &mut draws {
            d.light = [1.15; 3];
            d.veil = Veil::NONE;
        }
        draws
    }

    /// The feet and the yaw of a member of the offline crowd.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn crowd_feet(&self, i: usize) -> Option<(Vec3, f32)> {
        let m = self.crowd.get(i)?;
        Some((m.origin + Vec3::Z * Hull::Player.mins().z, m.yaw))
    }

    /// The offline crowd: every member stands in place and cycles through the animations,
    /// or, with `--crowd-fx`, fights (LOOK.md 13.6): its stance, its effects and the light
    /// of a blow on it are those of the frame `n` of its round, and nothing else.
    #[cfg(not(target_arch = "wasm32"))]
    #[allow(clippy::too_many_arguments)]
    pub fn push_crowd(
        &mut self,
        time: f32,
        n: u64,
        dt: f32,
        camera: Vec3,
        bsp: &Bsp,
        characters: &Characters,
        boxes: &mut Vec<EntityDraw>,
    ) {
        // The fight's frame first: the zone's word of a blow lights the body it landed on
        // in the frame it is shown (FEEL.md 3.5).
        if let Some(fight) = &mut self.fight {
            let feet = Vec3::Z * Hull::Player.mins().z;
            let members: Vec<crate::fx::crowd::Member> = self
                .crowd
                .iter()
                .enumerate()
                .map(|(i, m)| crate::fx::crowd::Member {
                    key: i as u32,
                    feet: m.origin + feet,
                    yaw: m.yaw,
                    aspects: crowd_aspects(i),
                })
                .collect();
            fight.frame(n, &members, camera);
        }
        for i in 0..self.crowd.len() {
            let (origin, yaw, frame, model) = {
                let m = &self.crowd[i];
                (m.origin, m.yaw, m.frame, m.model)
            };
            let times = self.crowd_act.as_ref().map(|a| a.0);
            let show = self.crowd_show.as_ref();
            let fighting = self.fight.is_some();
            let (state, speed, act) =
                crowd_stance(time, n, i, self.crowd.len(), fighting, show, times);
            if let Some(act) = act {
                let ability = self.crowd_act.as_ref().and_then(|a| a.1.clone());
                self.acts.insert(i as u32, (act, ability));
            }
            if let Some(size) = self.crowd_scales.get(i) {
                self.scaled(i as u32, *size);
            }
            let body = Body {
                key: i as u32,
                origin,
                yaw,
                pitch: 0.0,
                anim: state,
                crouched: false,
                frame,
                aspects: crowd_aspects(i),
                body: None,
                named: None,
                status: 0,
                model,
                distance: (origin - camera).length(),
                lit: self.fight.as_ref().map_or(0.0, |f| f.lit(i as u32)),
                prop: held(&self.crowd_props, i, self.crowd_prop),
                off: held(&self.crowd_offs, i, self.crowd_off),
                // The overlay was cut for the striker (`--worn`, LOOK.md 6.6): the
                // crowd's strikers wear it, the other frames stand bare.
                worn: if frame == 1 {
                    places(&self.crowd_worn).0
                } else {
                    [None; BODY_PLACES]
                },
                hide: if frame == 1 {
                    places(&self.crowd_worn).1
                } else {
                    0
                },
                patches: if frame == 1 {
                    let mut p = [None; BODY_PLACES];
                    for (o, id) in p.iter_mut().zip(&self.crowd_patches) {
                        *o = Some(*id);
                    }
                    p
                } else {
                    [None; BODY_PLACES]
                },
                sheathed: self.crowd_sheathed,
            };
            let shadows = self.shadows.len();
            self.push(&body, dt, bsp, characters, boxes);
            // A fight's shadows are one of its kinds: `--crowd-fx` without `shadow` has none
            // (and with `shadow@N`, none before frame N).
            let shadowless =
                |f: &crate::fx::crowd::CrowdFight| !f.kinds.at(crate::fx::crowd::Kind::Shadow, n);
            if self.fight.as_ref().is_some_and(shadowless) {
                self.shadows.truncate(shadows);
            }
            // Running on the spot: feed the stride the animator would have seen.
            if speed > 0.0
                && let Some(t) = self.tracks.get_mut(&(i as u32))
            {
                let (sin, cos) = yaw.to_radians().sin_cos();
                t.last = origin - Vec3::new(cos, sin, 0.0) * speed * dt;
            }
        }
    }

    /// Load what was asked for, upload what arrived, forget who left.
    pub fn end_frame(&mut self, gpu: &Gpu, characters: &mut Characters, content: &mut Content) {
        if let Some(cache) = &mut self.cache {
            cache.pump(gpu, characters);
        }
        if let Some(key) = self.bodies.ask_for(&self.wanted) {
            content.atlas(&key, self);
        }
        self.make_composite(gpu, characters);
        self.bodies.forget(self.frame);
        self.acts.clear();
        self.scales.clear();
        let frame = self.frame;
        self.tracks
            .retain(|_, t| frame - t.seen < FORGET_AFTER_FRAMES);
        let bodies = &self.bodies.by_slot;
        self.composites.retain(|(base, _), c| {
            let keep = frame - c.seen < COMPOSITE_FORGET_FRAMES && bodies.contains_key(base);
            if !keep {
                characters.remove(c.slot);
            }
            keep
        });
    }

    /// Keep this model on disk before all others (the own avatar).
    pub fn pin(&mut self, id: &ModelId) {
        if self.pinned != Some(*id) {
            self.pinned = Some(*id);
            if let Some(cache) = &self.cache {
                #[cfg(not(target_arch = "wasm32"))]
                cache.loader.disk.pin(id);
                #[cfg(target_arch = "wasm32")]
                cache.loader.store.pin(id);
            }
        }
    }

    pub fn revoke(&mut self, id: &ModelId, characters: &mut Characters) {
        if let Some(cache) = &mut self.cache {
            cache.revoke(id, characters);
        }
    }

    pub fn stats(&self) -> CacheStats {
        self.cache.as_ref().map(|c| c.stats).unwrap_or_default()
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn crowd_len(&self) -> usize {
        self.crowd.len()
    }
}

/// What a member of the shown crowd does `t` seconds into its own clock (`--crowd-state`,
/// CONTENT.md 9): the stance, the ground speed it runs at, and the times of the blow or
/// the cast it acts (a sword's, a bolt's, rounded), so that a row of members each a moment
/// behind the last is one motion laid out to look at.
fn shown(name: &str, t: f32, times: Option<Act>) -> (u8, f32, Option<Act>) {
    let blow = times.unwrap_or(Act {
        windup: 0.25,
        active: 0.08,
        recover: 0.45,
    });
    let spell = times.unwrap_or(Act {
        windup: 0.5,
        active: 0.0,
        recover: 0.0,
    });
    if t < 0.0 {
        return match name {
            "cast-walking" => (anim::RUN, 174.0, None),
            _ => (anim::IDLE, 0.0, None),
        };
    }
    match name {
        "walk" => (anim::RUN, 60.0, None),
        "jog" => (anim::RUN, 172.0, None),
        "run" => (anim::RUN, 290.0, None),
        "air" => (anim::AIR, 0.0, None),
        "guard" => (anim::GUARD, 0.0, None),
        "parry" => (anim::PARRY, 0.0, None),
        // (`sit-rise`: down for three seconds, and up again.)
        "sit" => (anim::SIT, 0.0, None),
        "sit-rise" if t < 3.0 => (anim::SIT, 0.0, None),
        "sit-rise" if t < 3.0 + rest::UP_SECS => (anim::RISE, 0.0, None),
        "kneel" => (anim::KNEEL, 0.0, None),
        "dead" => (anim::DEAD, 0.0, None),
        "hit" if t < 0.6 => (anim::STAGGER, 0.0, None),
        "blow" | "blow-running" => {
            let speed = if name == "blow" { 0.0 } else { 290.0 };
            let state = if t < blow.windup {
                anim::WINDUP
            } else if t < blow.windup + blow.active {
                anim::SWING
            } else if t < blow.windup + blow.active + blow.recover {
                anim::RECOVER
            } else {
                return (anim::IDLE, 0.0, None);
            };
            (state, speed, Some(blow))
        }
        // A cast's stance lasts as long as its script: with times given, to the bolt and
        // the `recover` after it (a projectile's script ends at the bolt).
        // (`cast-walking`: at the pace a row's `move_scale` of 0.6 leaves a run.)
        "cast" | "cast-walking" if t < spell.windup + times.map_or(0.7, |a| a.recover) => {
            let speed = if name == "cast" { 0.0 } else { 174.0 };
            (anim::CAST, speed, Some(spell))
        }
        "cast-walking" => (anim::RUN, 174.0, None),
        "dash" if t < 0.4 => (anim::DASH, 0.0, times),
        "use" if t < 1.2 => (anim::USE, 0.0, None),
        _ => (anim::IDLE, 0.0, None),
    }
}

/// The elements of member `i` of the offline crowd: one each, the six in turn.
#[cfg(not(target_arch = "wasm32"))]
fn crowd_aspects(i: usize) -> u8 {
    1 << (i % 6)
}

/// What member `i` of an offline crowd of `len` plays at `time` seconds and frame `n`: the
/// stance, the ground speed it runs on the spot at, and the times of what it acts. Its
/// round of six stances by the clock, three seconds each, at a run; or what
/// `--crowd-state` shows (`shown`, with `--crowd-act`'s `times`); or, `fighting`
/// (`--crowd-fx`), standing, the stance of its fight's round by the frame's number alone,
/// with the times of the blow or the cast it is in.
#[cfg(not(target_arch = "wasm32"))]
fn crowd_stance(
    time: f32,
    n: u64,
    i: usize,
    len: usize,
    fighting: bool,
    show: Option<&(String, f32)>,
    times: Option<Act>,
) -> (u8, f32, Option<Act>) {
    const STATES: [u8; 6] = [
        anim::IDLE,
        anim::RUN,
        anim::GUARD,
        anim::CAST,
        anim::WINDUP,
        anim::SWING,
    ];
    if fighting {
        use crate::fx::crowd::{CAST, CrowdFight, RECOVERY, SWING};
        let state = CrowdFight::stance(n, i);
        let act = match state {
            anim::WINDUP | anim::SWING | anim::RECOVER => Some(Act {
                windup: SWING.windup,
                active: SWING.active,
                recover: RECOVERY,
            }),
            anim::CAST => Some(Act {
                windup: CAST,
                active: 0.0,
                recover: 0.0,
            }),
            _ => None,
        };
        return (state, 0.0, act);
    }
    match show {
        // The last member began first: the row reads left to right in time.
        Some((name, lag)) => {
            let behind = (len - 1 - i) as f32 * lag;
            shown(name, time - 1.0 - behind, times)
        }
        None => (
            STATES[(i + (time / 3.0) as usize) % STATES.len()],
            300.0,
            None,
        ),
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn a_body_s_atlas_is_read_for_an_outfit_and_let_go_after_the_last() {
        let atlas = || BodyAtlas {
            tex_w: 4,
            tex_h: 4,
            texture: vec![0; 8],
            format: TextureFormat::Bc1Srgb,
        };
        let jerkin = |slot| (slot, [Some(0), None, None]);
        let held = |bodies: &Officials| {
            let held = bodies.by_slot.values().filter(|b| b.atlas.is_some());
            held.count()
        };
        let mut bodies = Officials::default();
        for (slot, key) in [(3, "soldier"), (5, "sorceress"), (7, "smith")] {
            bodies.know(slot, key);
        }
        assert_eq!(bodies.ask_for(&[]), None, "nobody wears a patch");
        let wanted = [jerkin(3), jerkin(5)];
        assert_eq!(bodies.ask_for(&wanted).as_deref(), Some("soldier"));
        assert_eq!(bodies.ask_for(&wanted).as_deref(), Some("sorceress"));
        assert_eq!(bodies.ask_for(&wanted), None, "each is asked for once");
        assert_eq!(bodies.next(wanted.to_vec(), 9), None, "neither is here");
        bodies.keep("soldier", atlas(), 10);
        let next = bodies.next(wanted.to_vec(), 10);
        assert_eq!(next, None, "reading it was enough for one frame");
        let next = bodies.next(wanted.to_vec(), 11);
        assert_eq!(
            next,
            Some(jerkin(3)),
            "one that never comes holds nobody up"
        );
        assert!(bodies.atlas(3, 20).is_some());
        assert_eq!(held(&bodies), 1);
        bodies.forget(20 + COMPOSITE_FORGET_FRAMES - 1);
        assert_eq!(held(&bodies), 1);
        bodies.forget(20 + COMPOSITE_FORGET_FRAMES);
        assert_eq!(held(&bodies), 0);
        let again = bodies.ask_for(&[jerkin(3)]);
        assert_eq!(again.as_deref(), Some("soldier"), "read again for the next");
    }

    /// LOOK.md 13.6: without `--crowd-fx` the offline crowd plays what it played before the
    /// flag: its round of six stances by the clock, three seconds each, running on the spot
    /// (or what `--crowd-state` shows). Fighting, it stands, and its stance is its fight's
    /// frame's, whatever the clock, with the sword's times for a blow and a cast's to its
    /// bolt.
    #[test]
    fn the_crowd_fights_only_when_told() {
        const STATES: [u8; 6] = [
            anim::IDLE,
            anim::RUN,
            anim::GUARD,
            anim::CAST,
            anim::WINDUP,
            anim::SWING,
        ];
        let show = ("blow".to_string(), 0.1);
        let mut seen = HashSet::new();
        for i in 0..48 {
            for n in 0..240u64 {
                let time = n as f32 * 0.05;
                let before = (STATES[(i + (time / 3.0) as usize) % 6], 300.0, None);
                assert_eq!(crowd_stance(time, n, i, 48, false, None, None), before);
                let laid_out = shown("blow", time - 1.0 - (47 - i) as f32 * 0.1, None);
                assert_eq!(
                    crowd_stance(time, n, i, 48, false, Some(&show), None),
                    laid_out
                );
                let (stance, speed, act) = crowd_stance(time, n, i, 48, true, None, None);
                assert_eq!(
                    (stance, speed, act),
                    crowd_stance(time + 7.0, n, i, 48, true, Some(&show), None),
                    "no clock"
                );
                assert_eq!(
                    (stance, speed),
                    (crate::fx::crowd::CrowdFight::stance(n, i), 0.0)
                );
                let blow = [anim::WINDUP, anim::SWING, anim::RECOVER].contains(&stance);
                assert_eq!(
                    act.map(|a| a.windup),
                    match stance {
                        _ if blow => Some(0.15),
                        anim::CAST => Some(0.2),
                        _ => None,
                    }
                );
                seen.insert(stance);
            }
        }
        let fought = [
            anim::IDLE,
            anim::WINDUP,
            anim::SWING,
            anim::RECOVER,
            anim::CAST,
        ];
        assert_eq!(seen, HashSet::from(fought));
    }
}

/// What a member of the crowd holds: its own entry of the list, else the crowd's.
#[cfg(not(target_arch = "wasm32"))]
fn held(list: &[Option<Option<usize>>], i: usize, all: Option<usize>) -> Option<usize> {
    list.get(i).copied().flatten().unwrap_or(all)
}

/// Rows of ten, three body widths apart, in front of `at` (the map's start, `--crowd-at`, on a
/// land the body's start), standing on whatever is under them in `world`, facing the start and
/// then turned `turn` degrees (180: their backs).
#[cfg(not(target_arch = "wasm32"))]
fn place_crowd(
    world: &dyn CollisionWorld,
    count: u32,
    turn: f32,
    at: Option<(Vec3, f32)>,
    only: Option<u32>,
    ids: &[ModelId],
    gap: f32,
) -> Vec<CrowdMember> {
    if count == 0 {
        return Vec::new();
    }
    let (start, yaw) = at.unwrap_or((Vec3::new(0.0, 0.0, 64.0), 0.0));
    let (sin, cos) = yaw.to_radians().sin_cos();
    let (forward, right) = (Vec3::new(cos, sin, 0.0), Vec3::new(sin, -cos, 0.0));
    let mut out = Vec::new();
    let mut slot = 0u32;
    while out.len() < count as usize && slot < count * 8 {
        let (row, col) = (slot / 10, slot % 10);
        slot += 1;
        // One member alone (`--crowd-only`): at the middle of the first row, as member
        // 5 stands in a full crowd, so the fitting room's framing holds.
        let (row, col, i) = match only {
            Some(k) if out.is_empty() => (0, 5, k as usize),
            Some(_) => break,
            None => (row, col, out.len()),
        };
        let p = start
            + forward * (160.0 + row as f32 * gap)
            + right * ((col as f32 - 4.5) * gap)
            + Vec3::Z * 32.0;
        // Drop the hull to the floor; skip a spot inside a wall or over a pit.
        let tr = world.trace(Hull::Player, p, p - Vec3::Z * 512.0);
        if tr.start_solid || tr.fraction >= 1.0 {
            continue;
        }
        // Facing the start, so the bench camera sees faces (or turned from it).
        out.push(CrowdMember {
            origin: tr.end,
            yaw: (yaw + 180.0 + turn).rem_euclid(360.0),
            // The mannequin's frame; generated models cycle through the four the same way.
            frame: (i % 4) as u8,
            model: (!ids.is_empty()).then(|| ids[i % ids.len()]),
        });
    }
    out
}

/// Keys of stall keepers among the animators: clear of entity ids and of `OWN`.
const STALL_KEYS: u32 = 0x4000_0000;

/// The keeper of a stall: a body standing behind its counter (ECONOMY.md 7). What it is
/// drawn as and wears is the app's to fill (`stalls_in_sight`).
pub fn stall_keeper(stall: &gm_net::control::StallEntry, camera: Vec3) -> Body {
    let feet = Vec3::from(stall.pos);
    let origin = feet - Vec3::Z * Hull::Player.mins().z;
    Body {
        key: STALL_KEYS | (stall.id as u32 & 0x0fff_ffff),
        origin,
        yaw: stall.yaw,
        pitch: 0.0,
        anim: anim::IDLE,
        crouched: false,
        frame: stall.frame,
        aspects: 0,
        body: stall.body,
        named: None,
        status: 0,
        model: stall.model,
        distance: (origin - camera).length(),
        lit: 0.0,
        prop: None,
        off: None,
        worn: [None; BODY_PLACES],
        hide: 0,
        patches: [None; BODY_PLACES],
        sheathed: stall.look.sheathed,
    }
}

/// How much larger than the pack made it a stall stands: its counter is then 32 units
/// high, at a body's waist.
pub const STALL_SCALE: f32 = 1.15;
/// How far before the keeper the middle of the counter is.
pub const STALL_OUT: f32 = 34.0;

/// The stall as the pack's model (LOOK.md 17): the counter before the keeper, facing the
/// buyer, under its own cloth. Two stalls of three are the standing one, whose banners
/// take the colour the stall's number gives (so neighbours differ); the third is the
/// cart. The counter's top is free: a board of 66 by 30 units, 32 over the ground, its
/// middle `STALL_OUT` before the keeper (the cart's the same, 127 long).
pub fn stall_stand(stall: &gm_net::control::StallEntry) -> crate::scenery::Extra {
    let (sin, cos) = stall.yaw.to_radians().sin_cos();
    let (front, left) = (Vec3::new(cos, sin, 0.0), Vec3::new(-sin, cos, 0.0));
    let cart = stall.id.rem_euclid(3) == 2;
    // The cart's body is not about its origin: its shafts reach 44 units to the right.
    let aside = if cart { 21.5 * STALL_SCALE } else { 0.0 };
    let colour = ASPECT_COLOURS[(stall.id.unsigned_abs() % 6) as usize];
    crate::scenery::Extra {
        model: crate::scenery::STALLS[cart as usize],
        at: Vec3::from(stall.pos) + front * STALL_OUT - left * aside,
        yaw: stall.yaw,
        scale: STALL_SCALE,
        // (The colours are the screen's; the shader's are light.)
        dye: (!cart).then(|| colour.map(|v| v * v)),
    }
}

/// The stall as boxes: a counter in front of the keeper and an awning on four posts. What
/// is drawn where the model is not: far off on a processor, or before it has arrived.
pub fn stall_boxes(stall: &gm_net::control::StallEntry, boxes: &mut Vec<EntityDraw>) {
    let c = Vec3::from(stall.pos);
    // Boxes are axis-aligned: the stall faces the nearest of the four directions.
    let quarter = (stall.yaw / 90.0).round().rem_euclid(4.0) as i32;
    let (f, r) = match quarter {
        0 => (Vec3::X, Vec3::NEG_Y),
        1 => (Vec3::Y, Vec3::X),
        2 => (Vec3::NEG_X, Vec3::Y),
        _ => (Vec3::NEG_Y, Vec3::NEG_X),
    };
    let mut push = |centre: Vec3, half_f: f32, half_r: f32, z0: f32, z1: f32, color: [f32; 3]| {
        let a = centre + f * half_f + r * half_r;
        let b = centre - f * half_f - r * half_r;
        boxes.push(EntityDraw {
            mins: a.min(b) + Vec3::Z * z0,
            maxs: a.max(b) + Vec3::Z * z1,
            color: [color[0], color[1], color[2], 1.0],
        });
    };
    let wood = [0.42, 0.28, 0.16];
    // The cloth takes its colour from the stall's id, so neighbours differ.
    let cloth = ASPECT_COLOURS[(stall.id.unsigned_abs() % 6) as usize].map(|v| 0.35 + 0.55 * v);
    push(c + f * 36.0, 10.0, 46.0, 1.0, 30.0, wood);
    push(c + f * 36.0, 13.0, 49.0, 30.0, 33.0, [0.55, 0.40, 0.25]);
    for (sf, sr) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
        push(
            c + f * (sf * 44.0) + r * (sr * 54.0),
            2.0,
            2.0,
            1.0,
            92.0,
            wood,
        );
    }
    push(c, 50.0, 60.0, 92.0, 96.0, cloth);
}
