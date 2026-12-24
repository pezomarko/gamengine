//! The look in one place (CLIENT.md 3, LOOK.md 2): the colours, and what a screen names
//! instead of a size or a colour: a text `Style`, an `Ink` and the `Ground` it stands on.
//! Behind them are the skin's six faces and its palette (`assets/content/ui/palette.toml`,
//! here as `palette`); a new skin changes the bundle and this file, not the screens.
//!
//! The rule of the skin: wood holds the player's things, paper is the game speaking.

use super::FaceId;

pub mod palette;

/// A plate over the world (94%: nothing informational stands on a see-through ground).
pub const PLATE: [f32; 4] = palette::PLATE;
/// A hairline on wood.
pub const EDGE: [f32; 4] = palette::OAK_LINE;
pub const WELL: [f32; 4] = palette::OAK_DEEP;
pub const BUTTON: [f32; 4] = palette::OAK_RISE;
pub const BUTTON_HOT: [f32; 4] = palette::HOT;
pub const BUTTON_DOWN: [f32; 4] = palette::OAK_DEEP;
/// The picked row of a list, the picked one of a choice.
pub const PICKED: [f32; 4] = palette::ROW_ON;
pub const TEXT: [f32; 4] = palette::BONE;
pub const FAINT: [f32; 4] = palette::DIM;
pub const OFF: [f32; 4] = palette::OFF;
/// A row that cannot be taken (`RowMark::Off`). The same ink as a button that is off:
/// anything dimmer is under 4.5 to 1 on wood, and the row is told from a plain row's
/// faint cells by being dim all along.
pub const OFF_DIM: [f32; 4] = palette::OFF;
pub const FOCUS: [f32; 4] = palette::GOLD;
/// A warning, an error, a loss, on wood.
pub const WARN: [f32; 4] = palette::BAD;
/// What was gained, on wood.
#[allow(dead_code)]
pub const GOOD: [f32; 4] = palette::GOOD;
/// The fills of the three bars (always with the label and the numbers beside, never on,
/// the fill) and the lit upper edge laid over a fill.
pub const HEALTH: [f32; 4] = palette::HP;
pub const STAMINA: [f32; 4] = palette::ST;
pub const MANA: [f32; 4] = palette::MP;
#[allow(dead_code)]
pub const SHINE: [f32; 4] = palette::SHINE;
/// Behind a card, over a cell that cools down.
#[allow(dead_code)]
pub const SHADE: [f32; 4] = palette::SHADE_DEEP;

/// What a text is, not how large it is: a screen names the role and the skin decides the
/// face (LOOK.md 2.3; sizes in pixels at 1080p, where a dot is two).
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Style {
    /// Captions, key caps, second lines, a bar's numbers: 18 px, the least there is.
    Small,
    /// Body, labels, values, buttons, rows: 22 px.
    #[default]
    Text,
    /// Names (people, abilities, things), the lead button: 28 px.
    Head,
    /// A name on a banner or a card; numbers over bodies: 40 px.
    Big,
    /// Fixed strings only: stages, places, a window's or a card's title: the title face,
    /// 35 px. Never a name from data.
    Title,
    /// The largest fixed strings: a card's headline, 60 px.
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
/// whether the atlas is a bundle's (it has the text face, and with it the small, head and
/// big ones) and whether it has the title face (and with it the display one). Every face
/// is drawn at the screen's whole scale: a texel is a pixel. Without a bundle everything
/// is the built-in face, small print at half the scale (never under one dot a texel: the
/// caller clamps).
#[allow(dead_code)]
pub fn face_of(style: Style, has_text: bool, has_title: bool) -> (FaceId, f32) {
    if !has_text {
        let part = if style == Style::Small { 0.5 } else { 1.0 };
        return (FaceId::Small, part);
    }
    let face = match style {
        Style::Small => FaceId::Caption,
        Style::Text => FaceId::Text,
        Style::Head => FaceId::Head,
        Style::Big => FaceId::Big,
        Style::Title if has_title => FaceId::Title,
        Style::Title => FaceId::Head,
        Style::Display if has_title => FaceId::Display,
        Style::Display => FaceId::Big,
    };
    (face, 1.0)
}

/// The colour of an ink on a ground (LOOK.md 2.1): every pair is 4.5 to 1 or better on
/// every shade of its ground (the test below computes them). On paper gold is the red
/// ink: what is picked, a section's head.
#[allow(dead_code)]
pub fn ink_of(ink: Ink, ground: Ground) -> [f32; 4] {
    match (ground, ink) {
        (Ground::Wood, Ink::Bone) => palette::BONE,
        (Ground::Wood, Ink::Dim) => palette::DIM,
        (Ground::Wood, Ink::Off) => palette::OFF,
        (Ground::Wood, Ink::Gold) => palette::GOLD,
        (Ground::Wood, Ink::Good) => palette::GOOD,
        (Ground::Wood, Ink::Bad) => palette::BAD,
        (Ground::Paper, Ink::Bone) => palette::INK,
        (Ground::Paper, Ink::Dim) => palette::INK_DIM,
        (Ground::Paper, Ink::Off) => palette::INK_OFF,
        (Ground::Paper, Ink::Gold | Ink::Bad) => palette::INK_RED,
        (Ground::Paper, Ink::Good) => palette::INK_GREEN,
    }
}

/// The ground a piece of the skin gives the words on it, where that is not the ground it
/// is drawn on: a key cap on wood is paper and on paper is wood, the open tab, the picked
/// segment and the lead button carry ink. (`None`: the ground around it.)
#[allow(dead_code)]
pub fn ground_on(piece: &str) -> Option<Ground> {
    match piece {
        "keycap" | "tab_on" | "seg_on" | "seg_paper" | "paper" | "paper_inset" | "row_on_paper" => {
            Some(Ground::Paper)
        }
        "button_lead" | "button_lead_hot" | "button_lead_down" | "button_lead_off" => {
            Some(Ground::Paper)
        }
        "keycap_dark" | "button" | "button_hot" | "button_down" | "button_off" | "tab" | "seg"
        | "plate" | "tooltip" | "window" | "well" | "row_on" | "toast" | "tag" | "cell"
        | "seg_on_paper" | "chip_good" | "chip_bad" => Some(Ground::Wood),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `palette.toml` as the table of names and `#rrggbb[aa]`.
    fn table() -> Vec<(String, [u8; 4])> {
        include_str!("../../../../assets/content/ui/palette.toml")
            .lines()
            .filter_map(|l| {
                let (name, rest) = l.split_once('=')?;
                let hex = rest.split('"').nth(1)?.strip_prefix('#')?;
                let byte = |i: usize| u8::from_str_radix(hex.get(i..i + 2)?, 16).ok();
                let a = if hex.len() == 8 { byte(6)? } else { 255 };
                Some((name.trim().to_string(), [byte(0)?, byte(2)?, byte(4)?, a]))
            })
            .collect()
    }

    fn linear(v: u8) -> f32 {
        let c = v as f32 / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    }

    fn of(name: &str) -> [f32; 4] {
        let (_, c) = table()
            .into_iter()
            .find(|(n, _)| n == name)
            .unwrap_or_else(|| panic!("palette.toml has no `{name}`"));
        [
            linear(c[0]),
            linear(c[1]),
            linear(c[2]),
            c[3] as f32 / 255.0,
        ]
    }

    /// WCAG's contrast of two opaque colours in linear light.
    fn contrast(a: [f32; 4], b: [f32; 4]) -> f32 {
        let lum = |c: [f32; 4]| 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
        let (hi, lo) = (lum(a).max(lum(b)), lum(a).min(lum(b)));
        (hi + 0.05) / (lo + 0.05)
    }

    /// `over` laid on `under` at its own alpha, as CSS and a mockup lay it (in sRGB).
    fn laid(over: &str, under: [u8; 3]) -> [f32; 4] {
        let (_, c) = table().into_iter().find(|(n, _)| n == over).unwrap();
        let a = c[3] as f32 / 255.0;
        let mix = |i: usize| (c[i] as f32 * a + under[i] as f32 * (1.0 - a)).round() as u8;
        [linear(mix(0)), linear(mix(1)), linear(mix(2)), 1.0]
    }

    /// The constants of `palette.rs` are the table's colours (scripts/dev/skin-gen.py
    /// writes both the pieces and the constants from it), and the theme's names are the
    /// table's roles.
    #[test]
    fn the_theme_is_the_palette() {
        let close = |a: [f32; 4], b: [f32; 4]| a.iter().zip(b).all(|(x, y)| (x - y).abs() < 2e-5);
        for (name, want, have) in [
            ("oak", of("oak"), palette::OAK),
            ("oak_deep", of("oak_deep"), WELL),
            ("oak_rise", of("oak_rise"), BUTTON),
            ("oak_line", of("oak_line"), EDGE),
            ("plate", of("plate"), PLATE),
            ("row_on", of("row_on"), PICKED),
            ("bone", of("bone"), TEXT),
            ("dim", of("dim"), FAINT),
            ("off", of("off"), OFF),
            ("gold", of("gold"), FOCUS),
            ("good", of("good"), GOOD),
            ("bad", of("bad"), WARN),
            ("hp", of("hp"), HEALTH),
            ("st", of("st"), STAMINA),
            ("mp", of("mp"), MANA),
            ("paper", of("paper"), palette::PAPER),
            ("ink", of("ink"), ink_of(Ink::Bone, Ground::Paper)),
            ("ink_dim", of("ink_dim"), ink_of(Ink::Dim, Ground::Paper)),
            ("ink_off", of("ink_off"), ink_of(Ink::Off, Ground::Paper)),
            ("ink_red", of("ink_red"), ink_of(Ink::Gold, Ground::Paper)),
            (
                "ink_green",
                of("ink_green"),
                ink_of(Ink::Good, Ground::Paper),
            ),
            ("shine", of("shine"), SHINE),
        ] {
            assert!(
                close(want, have),
                "{name}: {have:?} is not the table's {want:?}"
            );
        }
        assert!((PLATE[3] - 0.94).abs() < 0.005, "a plate is 94% there");
    }

    /// LOOK.md 2.1: every ink is 4.5 to 1 or better on every shade of its ground. Wood is
    /// a window's body, a well, a raised button, the picked row and a plate over white
    /// (the brightest thing a plate can stand over); paper is a card and its inset.
    #[test]
    fn every_ink_reads_on_its_ground() {
        const INKS: [Ink; 6] = [
            Ink::Bone,
            Ink::Dim,
            Ink::Off,
            Ink::Gold,
            Ink::Good,
            Ink::Bad,
        ];
        let wood = [
            ("oak", of("oak")),
            ("oak_deep", of("oak_deep")),
            ("oak_rise", of("oak_rise")),
            ("row_on", of("row_on")),
            ("off_fill", of("off_fill")),
            ("a plate over white", laid("plate", [255, 255, 255])),
            ("a plate over the sky", laid("plate", [64, 180, 232])),
        ];
        let paper = [("paper", of("paper")), ("paper_shade", of("paper_shade"))];
        let mut least = f32::MAX;
        for (grounds, ground) in [(&wood[..], Ground::Wood), (&paper[..], Ground::Paper)] {
            for (name, shade) in grounds {
                for ink in INKS {
                    let c = contrast(ink_of(ink, ground), *shade);
                    least = least.min(c);
                    assert!(c >= 4.5, "{ink:?} on {name}: {c:.2} to 1");
                }
            }
        }
        // What stands on a piece of its own colour: a button's words under the pointer,
        // the ink on a lead button in each of its states, a key cap's letter.
        for (what, ink, ground) in [
            ("bone on a hot button", of("bone"), of("hot")),
            ("ink on the lead button", of("ink"), of("gold")),
            ("ink on the lead button, hot", of("ink"), of("gold_hot")),
            ("ink on the lead button, down", of("ink"), of("gold_foot")),
            ("ink on the lead button, off", of("ink"), of("lead_off")),
            ("ink on a key cap", of("ink"), of("paper")),
            ("bone on a dark key cap", of("bone"), of("oak")),
            ("bone on a tooltip", of("bone"), of("tooltip")),
        ] {
            let c = contrast(ink, ground);
            assert!(c >= 4.5, "{what}: {c:.2} to 1");
        }
        assert!(
            (4.5..5.0).contains(&least),
            "the least pair is {least:.2} to 1"
        );
    }

    /// A style has a face of its own in a bundle's atlas, drawn at the whole scale, and
    /// the built-in face without one.
    #[test]
    fn a_style_is_a_face() {
        let faces: Vec<FaceId> = [
            Style::Small,
            Style::Text,
            Style::Head,
            Style::Big,
            Style::Title,
            Style::Display,
        ]
        .into_iter()
        .map(|s| {
            let (face, part) = face_of(s, true, true);
            assert_eq!(part, 1.0, "{s:?} is drawn at the whole scale");
            face
        })
        .collect();
        for (i, a) in faces.iter().enumerate() {
            assert_ne!(*a, FaceId::Small, "the built-in face is no style's");
            assert!(
                faces[i + 1..].iter().all(|b| a != b),
                "{a:?} serves two styles"
            );
        }
        assert_eq!(face_of(Style::Title, true, false).0, FaceId::Head);
        assert_eq!(face_of(Style::Head, false, false), (FaceId::Small, 1.0));
        assert_eq!(face_of(Style::Small, false, false), (FaceId::Small, 0.5));
    }
}
