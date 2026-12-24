//! My character (CLIENT.md 4.5): one window of four tabs (`window`: the build, the gear,
//! the skills, the journey), where an unbound character changes its points, its elements
//! and its control style live (`link`, START.md 3.1). The build editor here is the
//! creation screen's (BODIES.md 6.7) and the game master's (GM.md 4), which wears any
//! build at once.

mod gear;
mod journey;
mod link;
pub use link::BuildLink;
mod me;
mod skills;
pub use skills::SkillCell;
mod window;
pub use window::{
    GearEvents, GearFacts, HIGH, MyCharacter, SheetAction, SheetOut, SheetView, Tab, WIDE,
};

/// The build editor with its lists and its words (`editor.rs`, `kit.rs`, `describe.rs`):
/// the game master's alone since creation places no points (START.md 3), and so the
/// native client's alone (WEB.md 9). What the three share is in `shared`.
#[cfg(not(target_arch = "wasm32"))]
mod describe;
#[cfg(not(target_arch = "wasm32"))]
mod editor;
#[cfg(not(target_arch = "wasm32"))]
mod kit;
#[cfg(not(target_arch = "wasm32"))]
mod shared;
#[cfg(not(target_arch = "wasm32"))]
pub use describe::*;
#[cfg(not(target_arch = "wasm32"))]
pub use editor::*;

#[cfg(test)]
pub(crate) mod tests;
