//! gm-model: avatar models (`docs/MODELS.md`).
//!
//! - [`rig`]: the standard rig, 24 bones of the body and 30 of the fingers; a bone is its
//!   pivot.
//! - [`format`]: the ingested `.gmm` container, its strict reader and its limits.
//! - [`bc1`]: BC1 decoding for GPUs without it, previews and tests.
//! - [`pose`]: poses and skinning matrices.
//! - [`grip`]: how a prop lies in the hand, each hold's stance, the second hand's reach.
//! - [`anim`]: the shared animation set: the procedural poses and the clips' player.
//! - [`hand`]: the hand's shape, a layer over any pose, measured on the body's own mesh.
//! - [`rest`]: the resting pose, solved for each body so that what touches the ground does.
//! - [`reach`]: an arm or a leg bent to a place, its elbow or knee staying on its side.
//! - [`keyed`]: a pose set by hand over a clip, and the clip that is baked of the two.
//! - [`clips`]: authored clips for that set (`clips.gmk`, MODELS.md 9.1) and their sampler.
//! - [`mannequin`]: the generated stand-in figure and its finer variants.
//! - [`det`]: the arithmetic every machine agrees on, for what must hash the same everywhere.
//! - [`etc`]: ETC2 RGB8 block coding, for the GPUs that have ETC2 and not BC1.
//! - [`fx`]: effect recipes as the content writes them and the client draws them (FEEL.md 4).
//! - [`atlas`]: the client's one texture of pictures (`ui.gma`, LOOK.md 2.2) and its reader.
//! - [`smallfont`]: the five-by-seven font, face 0 of that atlas and the client's fallback.
//! - [`manifest`]: what the content bundle holds (`manifest.gmc`, CONTENT.md 5.2).
//! - [`patch`]: a cloth patch over a body's atlas (`.gmp`, LOOK.md 6.6) and the composite.
//! - [`worldpack`]: the world's tiles (`.gmt`) and their index (`world.gmw`, CONTENT.md 15).
//! - [`sound`]: the sound's patches, rendered and pinned (SOUND.md 2), whose names the content
//!   check knows (FEEL.md 4).
//! - [`music`]: the music's player without its mixer (MUSIC.md): the streams, the clock, the
//!   bank of recorded notes, the voices and their pool, a piece rendered to samples.
//!
//! Small on purpose: the client links this crate, and nothing here parses an upload. Uploads
//! are `gm-ingest`'s business, in a worker process of the hub.
#![forbid(unsafe_code)]

pub mod anim;
pub mod atlas;
pub mod bc1;
pub mod blow;
pub mod clips;
pub mod det;
pub mod envelope;
pub mod etc;
pub mod format;
pub mod fx;
pub mod grip;
pub mod hand;
pub mod keyed;
pub mod manifest;
pub mod mannequin;
pub mod music;
pub mod patch;
pub mod png;
pub mod pose;
pub mod raster;
pub mod reach;
pub mod report;
pub mod rest;
pub mod rig;
pub mod smallfont;
pub mod sound;
pub mod steady;
pub mod stow;
pub mod worldpack;

pub use format::{Model, ModelError, ModelId, Vertex, id_from_hex, id_hex, limits, model_id};
pub use patch::Patch;
pub use pose::{Pose, skin_matrices};
pub use rig::BONES;
