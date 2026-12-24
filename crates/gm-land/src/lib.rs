//! gm-land: land of heightfield tiles (docs/WORLD.md).
//!
//! - [`tile`]: the tile, its grid of heights in quarter units and its holes (WORLD.md 2.1).
//! - [`file`]: the tile's file: a header and tagged sections, deflated (WORLD.md 2.1).
//! - [`noise`]: integer noise for generators, the same on every machine.
//! - [`ground`]: tiles in one frame whose origin is a tile corner (WORLD.md 3).
//! - [`trace`]: the collider: `gm_core::trace::CollisionWorld` for a [`Ground`] (WORLD.md 4).
//! - [`solid`]: convex solids standing on the land, at any yaw, with gables (WORLD.md 2.2).
//! - [`make`]: solids from a generator's descriptions, the only place a yaw is turned.
//! - [`piece`]: BSP maps placed on the land, clipped to their inner bounds (WORLD.md 2.2).
//! - [`world`]: [`LandWorld`], the ground, its solids and its pieces as one `CollisionWorld`.
#![forbid(unsafe_code)]

pub mod file;
pub mod ground;
pub mod make;
pub mod noise;
pub mod piece;
pub mod solid;
pub mod tile;
pub mod trace;
pub mod world;

pub use ground::{Ground, GroundError};
pub use piece::{Piece, PieceError};
pub use solid::{Roof, Solid, SolidError};
pub use tile::{Scale, Tile, TileError};
pub use world::{LandWorld, WorldError};
