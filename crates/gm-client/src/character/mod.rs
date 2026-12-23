//! The character's page (CLIENT.md 4.5): the body, its thirty points, its elements and
//! what its hands bring, read, not edited (MATRIX.md 20, 2026-10-20: a build is set at
//! creation and there is no trainer). The build editor here is the creation screen's
//! (BODIES.md 6.7) and the game master's (GM.md 4), which wears any build at once.

use crate::id;
#[cfg(not(target_arch = "wasm32"))]
use gm_core::build::MAX_ACTIVES;
use gm_core::build::{AbilityDef, Build, BuildError, ContentPack, Slot, Worn};
use gm_core::matrix::{Aspects, Attributes, Element};
use gm_core::tick::TickRate;
use gm_core::vocab::{ArchetypeFrame, Guard, Mode, MoveKind, Origin, Shape, Trigger, Verb};

use crate::showcase;
use crate::ui::{self, Canvas, Column, Id, Key, Rect, Ui};
#[cfg(not(target_arch = "wasm32"))]
use crate::ui::{ListEvent, RowMark};

mod editor;
pub use editor::*;
/// The kit's lists of the game master's page (GM.md 4), which a browser has not (WEB.md 9).
#[cfg(not(target_arch = "wasm32"))]
mod kit;
#[cfg(not(target_arch = "wasm32"))]
use kit::*;
mod describe;
pub use describe::*;
mod page;
pub use page::*;

/// The editor's panel, in units: as wide as this where the frame allows (two columns:
/// the body on the left, the kit's lists on the right, every ability in sight), else
/// what the frame has less a margin.
pub const EDITOR_WIDE: f32 = 820.0;
/// The body's column, in units.
const BODY_WIDE: f32 = 296.0;
/// The presets' row has a label before the buttons from this width (units) up.
const PRESET_LABEL_AT: f32 = 700.0;
/// A kit column at least this wide (units) shows the actives in two lists side by
/// side; narrower, in one that scrolls.
const SPLIT_ACTIVES_AT: f32 = 420.0;
/// The attributes' rows: a line and a little, not a button's height (five of them),
/// and a little apart.
const ATTR_ROW_EXTRA: f32 = 2.0;
const ATTR_GAP: f32 = 2.0;

#[cfg(test)]
mod tests;
