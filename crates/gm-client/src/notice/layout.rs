//! Where the lanes stand in a frame (mockups 05, 06, 07 and their 720p proofs).

use crate::ui::Rect;

/// A frame under this many dots wide is narrow (1280×720 is 640): the HUD's plates leave
/// less of it free, and the lanes move.
const NARROW_DOTS: f32 = 760.0;
/// Under this many dots of height the bottom left corner belongs to the hotbar.
const LOW_DOTS: f32 = 440.0;

/// The anchors of the lanes, in pixels. `HudLayout::of` places them as the mockups do in a
/// frame with the HUD's plates where the mockups have them; the HUD, which knows where its
/// plates really are (the tracker's foot, the hotbar's top), moves an anchor by writing
/// the field.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct HudLayout {
    pub size: (f32, f32),
    pub scale: f32,
    /// The card lane's slot: a card is drawn inside it, in its middle.
    pub card: Rect,
    /// The banner lane: a banner hangs from the top of this room, in its middle, no wider
    /// than it.
    pub banner: Rect,
    /// The teaching lane: the strip stands on the foot of this room, in its middle.
    pub teach: Rect,
    /// The prompt lane: the middle of the plate's upper edge (under the aim; right of the
    /// own body in third person), and how far right the plate may reach: one too wide
    /// for that slides left.
    pub prompt: (f32, f32),
    pub prompt_right: f32,
    /// The toast lane: toasts hang from the top of this room, against its right edge.
    /// `None`: not drawn (a phone has the buttons there; the chat plate has the line).
    pub toasts: Option<Rect>,
    /// The chat plate: it stands on the foot of this room and is as wide as it.
    pub chat: Rect,
    /// The corner plate's lower right corner; `None` where it would touch the hotbar.
    pub corner: Option<(f32, f32)>,
}

impl HudLayout {
    /// The lanes of a frame of `size` pixels at `scale` pixels a dot; `touch` on a
    /// device played with fingers.
    pub(crate) fn of(size: (f32, f32), scale: f32, touch: bool) -> HudLayout {
        let (w, h) = size;
        let s = scale;
        let narrow = w < NARROW_DOTS * s;
        let low = narrow || h < LOW_DOTS * s;
        let margin = 10.0 * s;
        let teach_foot = h - 98.0 * s;
        let toast_top = if narrow { 160.0 * s } else { 150.0 * s };
        // In a narrow frame the toasts keep to the tracker's column and the prompt to the
        // left of it: there the two lanes reach the same height.
        let toast_w = if narrow { 190.0 * s } else { 300.0 * s }
            .min(w * 0.5)
            .round();
        let toast_x = w - margin - toast_w;
        // A banner hangs between the own plate and the tracker where the frame has that
        // room (960 dots: 1080p). Where it has not, under the own plate and left of the
        // tracker's column (over the squad's plate, where there is one, for its seconds).
        let column = w - margin - if narrow { 190.0 * s } else { 200.0 * s };
        let banner_w = 460.0 * s;
        let banner = if w >= 930.0 * s {
            Rect::new(
                ((w - banner_w) * 0.5).round(),
                75.0 * s,
                banner_w,
                130.0 * s,
            )
        } else {
            let room = column - 6.0 * s - margin;
            Rect::new(margin, 86.0 * s, banner_w.min(room), 100.0 * s)
        };
        let banner_y = banner.y;
        let chat_w = if narrow { 200.0 * s } else { 215.0 * s };
        let chat_foot = if low { h - 90.0 * s } else { h - 12.0 * s };
        HudLayout {
            size,
            scale,
            card: Rect::centred(
                size,
                (620.0 * s).min(w - 2.0 * margin),
                (352.0 * s).min(h - 8.0 * s),
            ),
            banner,
            teach: Rect::new(margin, banner_y, w - 2.0 * margin, teach_foot - banner_y),
            // (Over the lesson's strip, where a low frame brings the two together.)
            prompt: (
                (w * 0.61).round(),
                (h * 0.59).round().min(teach_foot - 52.0 * s),
            ),
            prompt_right: if narrow && !touch {
                toast_x - 6.0 * s
            } else {
                w - margin
            },
            toasts: (!touch)
                .then(|| Rect::new(toast_x, toast_top, toast_w, teach_foot - toast_top)),
            chat: Rect::new(margin, toast_top, chat_w, chat_foot - toast_top),
            corner: (!low && !touch).then_some((w - margin, h - margin)),
        }
    }

    /// The view is from the own eyes: the prompt stands under the aim itself.
    pub(crate) fn first_person(mut self) -> HudLayout {
        self.prompt.0 = (self.size.0 * 0.5).round();
        self
    }
}
