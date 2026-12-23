//! The look in one place (CLIENT.md 3, LOOK.md 2): the colours, and what a screen names
//! instead of a size or a colour: a text `Style`, an `Ink` and the `Ground` it stands on.
//! Behind them are today's two faces and today's pieces; a new skin changes this file and
//! the bundle, not the screens.

use super::FaceId;

pub const PLATE: [f32; 4] = [0.06, 0.06, 0.08, 0.88];
pub const EDGE: [f32; 4] = [0.36, 0.36, 0.46, 1.0];
pub const WELL: [f32; 4] = [0.02, 0.02, 0.03, 0.90];
pub const BUTTON: [f32; 4] = [0.17, 0.17, 0.24, 1.0];
pub const BUTTON_HOT: [f32; 4] = [0.26, 0.26, 0.37, 1.0];
pub const BUTTON_DOWN: [f32; 4] = [0.34, 0.34, 0.48, 1.0];
pub const PICKED: [f32; 4] = [0.22, 0.26, 0.40, 1.0];
pub const TEXT: [f32; 4] = [0.92, 0.92, 0.88, 1.0];
pub const FAINT: [f32; 4] = [0.60, 0.60, 0.62, 1.0];
pub const OFF: [f32; 4] = [0.40, 0.40, 0.42, 1.0];
/// A row that cannot be taken (`RowMark::Off`): dimmer than a button that is off, so
/// that it is told from a plain row's faint cells at a glance.
pub const OFF_DIM: [f32; 4] = [0.33, 0.33, 0.36, 1.0];
pub const FOCUS: [f32; 4] = [0.90, 0.75, 0.20, 1.0];
pub const WARN: [f32; 4] = [0.95, 0.55, 0.15, 1.0];
/// What was gained, on wood (the HUD's green).
#[allow(dead_code)]
pub const GOOD: [f32; 4] = [0.25, 0.75, 0.30, 1.0];

/// What a text is, not how large it is: a screen names the role and the skin decides the
/// face. Until the bundle has a face for each (the skin's package), a role is drawn with
/// the nearest of today's two: see `face_of`.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Style {
    /// Captions, key caps, second lines, a bar's numbers.
    Small,
    /// Body, labels, values, buttons, rows.
    #[default]
    Text,
    /// Names (people, abilities, things), the lead button.
    Head,
    /// A name on a banner or a card; numbers over bodies.
    Big,
    /// Fixed strings only: stages, places, a window's or a card's title.
    Title,
    /// The largest fixed strings: a card's headline.
    Display,
}

/// The colour of a text by what it means; the `Ground` decides the actual colour.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Ink {
    /// The main text.
    #[default]
    Bone,
    /// Secondary.
    Dim,
    /// What is off or locked.
    Off,
    /// Titles, the focus, what is picked.
    Gold,
    /// A gain, "done".
    Good,
    /// An error, a warning, a loss.
    Bad,
}

/// What a text stands on: wood holds the player's things, paper is the game speaking.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Ground {
    #[default]
    Wood,
    Paper,
}

/// The face a style is drawn in and the part of the screen's scale it is drawn at, given
/// whether the atlas has the text face and the title face. Today: `Small` is the text face
/// at half the scale (never under one dot a texel: the caller clamps), `Text` and `Head`
/// the text face, `Big`, `Title` and `Display` the title face; without a bundle everything
/// is the built-in face.
#[allow(dead_code)]
pub fn face_of(style: Style, has_text: bool, has_title: bool) -> (FaceId, f32) {
    let text = if has_text {
        FaceId::Text
    } else {
        FaceId::Small
    };
    let title = if has_title { FaceId::Title } else { text };
    match style {
        Style::Small => (text, 0.5),
        Style::Text | Style::Head => (text, 1.0),
        Style::Big | Style::Title | Style::Display => (title, 1.0),
    }
}

/// The colour of an ink on a ground. Until the skin has a paper of its own, paper is
/// drawn as a dark plate (`Ui::paper`), so both grounds take the colours of wood.
#[allow(dead_code)]
pub fn ink_of(ink: Ink, ground: Ground) -> [f32; 4] {
    let _ = ground;
    match ink {
        Ink::Bone => TEXT,
        Ink::Dim => FAINT,
        Ink::Off => OFF,
        Ink::Gold => FOCUS,
        Ink::Good => GOOD,
        Ink::Bad => WARN,
    }
}
