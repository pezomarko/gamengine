//! gm-land: land of heightfield tiles (docs/WORLD.md).
//!
//! - [`tile`]: the tile, its grid of heights in quarter units and its holes (WORLD.md 2.1).
//! - [`file`]: the tile's file: a header and tagged sections, deflated (WORLD.md 2.1).
//! - [`noise`]: integer noise for generators, the same on every machine.
//! - [`ground`]: tiles in one frame whose origin is a tile corner (WORLD.md 3).
//! - [`trace`]: the collider: `gm_core::trace::CollisionWorld` for a [`Ground`] (WORLD.md 4).
#![forbid(unsafe_code)]

pub mod file;
pub mod ground;
pub mod noise;
pub mod tile;
pub mod trace;

pub use ground::{Ground, GroundError};
pub use tile::{Scale, Tile, TileError};
