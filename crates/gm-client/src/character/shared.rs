//! What the build editor's three files share (`editor.rs`, `kit.rs`, `describe.rs`): what
//! they name of the rules and of the toolkit, each other's parts, and the editor's
//! measures.

pub(super) use crate::id;
pub(super) use crate::ui::{self, Canvas, Column, Id, ListEvent, Rect, RowMark, Ui};
pub(super) use gm_core::build::{
    AbilityDef, Build, BuildError, ContentPack, MAX_ACTIVES, Slot, Worn,
};
pub(super) use gm_core::matrix::{Aspects, Attributes, Element};
pub(super) use gm_core::tick::TickRate;
pub(super) use gm_core::vocab::{
    ArchetypeFrame, Guard, Mode, MoveKind, Origin, Shape, Trigger, Verb,
};

pub(super) use super::describe::*;
pub(super) use super::editor::*;
pub(super) use super::kit::*;

/// The editor's panel, in units: as wide as this where the frame allows (two columns:
/// the body on the left, the kit's lists on the right, every ability in sight), else
/// what the frame has less a margin.
pub const EDITOR_WIDE: f32 = 820.0;
/// The body's column, in units.
pub(super) const BODY_WIDE: f32 = 296.0;
/// The presets' row has a label before the buttons from this width (units) up.
pub(super) const PRESET_LABEL_AT: f32 = 700.0;
/// A kit column at least this wide (units) shows the actives in two lists side by
/// side; narrower, in one that scrolls.
pub(super) const SPLIT_ACTIVES_AT: f32 = 420.0;
/// The attributes' rows: a line and a little, not a button's height (five of them),
/// and a little apart.
pub(super) const ATTR_ROW_EXTRA: f32 = 2.0;
pub(super) const ATTR_GAP: f32 = 2.0;
