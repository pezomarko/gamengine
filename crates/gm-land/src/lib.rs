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
//! - [`world`]: [`LandWorld`], the ground, its solids and its pieces as one `CollisionWorld`,
//!   with the lookups: a point's zone, ground and water.
//! - [`regions`]: zones and bodies of water, outlines of the land's frame (WORLD.md 2.3, 2.4).
//! - [`gate`]: gates across roads that open by the journey, walls to whom they are shut.
//! - [`land`]: the land on disk, a manifest, its tiles and its pieces (WORLD.md 14).
//! - [`shape`]: a solid as it is drawn, its faces as polygons of its corners (WORLD.md 8).
#![forbid(unsafe_code)]

pub mod file;
pub mod gate;
pub mod ground;
pub mod land;
pub mod make;
pub mod noise;
pub mod piece;
pub mod regions;
pub mod shape;
pub mod solid;
pub mod tile;
pub mod trace;
pub mod world;

pub use ground::{Ground, GroundError};
pub use land::{LandDir, LandError, Manifest, Source};
pub use piece::{Piece, PieceError};
pub use solid::{Roof, Solid, SolidError};
pub use tile::{Scale, Tile, TileError};
pub use world::{GroundAt, LandWorld, Parts, Prepared, WorldError};
