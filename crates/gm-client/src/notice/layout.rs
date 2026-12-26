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
    /// The banner lane: a banner hangs from the top of this room, no wider than it, in the
    /// middle of the frame, or as near to it as the room lets it stand.
    pub banner: Rect,
    /// The teaching lane: the strip stands on the foot of this room, in its middle.
    pub teach: Rect,
    /// The prompt lane: the middle of the plate's upper edge (under the aim; right of the
    /// own body in third person), and the room the plate keeps to, left and right: one
    /// too wide where it would stand slides.
    pub prompt: (f32, f32),
    pub prompt_room: (f32, f32),
    /// The toast lane: toasts hang from the top of this room, against its right edge;
    /// one that would pass its foot is not drawn (the chat plate has its line).
    /// `None`: none is drawn (a phone has its buttons there).
    pub toasts: Option<Rect>,
    /// The chat plate: it stands on the foot of this room and is as wide as it; the room's
    /// height is the rows the log shows while its line is closed.
    pub chat: Rect,
    /// How far up the log reaches while its line is open: the foot of the plates at the top
    /// left, the own and the squad's.
    pub chat_top: f32,
    /// The corner plate's lower right corner; `None` where it would touch the hotbar.
    pub corner: Option<(f32, f32)>,
    /// The frame is low: the lanes share the height over the bar, and the chat plate folds
    /// away while a lesson is up (`Chat::folds`).
    pub low: bool,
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
        // The lesson's strip: 26 dots high, its foot 98 over the frame's.
        let teach_foot = h - 98.0 * s;
        let teach_top = teach_foot - 26.0 * s;
        // In a low frame the lanes share the height between the plates and the lesson:
        // the toasts keep to the tracker's column there, the chat plate to the left
        // column over the lesson, and the prompt to what is between them.
        let toast_top = if narrow { 152.0 * s } else { 150.0 * s };
        // (Beside the hotbar: seven cells reach 213 dots left of the frame's middle. At 1440p,
        // 853 dots across, the plate stood on the first cell's name.)
        let beside_bar = w * 0.5 - 219.0 * s - margin;
        let chat_w = if narrow {
            200.0 * s
        } else {
            (215.0 * s).min(beside_bar).round()
        };
        // (Two rows of the log in a low frame, under the banner's room; eight where it has
        // the corner to itself.)
        let chat = if low {
            Rect::new(margin, teach_top - 40.0 * s, chat_w, 36.0 * s)
        } else {
            Rect::new(margin, h - 126.0 * s, chat_w, 114.0 * s)
        };
        // A banner hangs in the middle of the frame. Where the widest of a new skill clears
        // the own plate and the tracker there (768 dots; 1080p is 960 of them, 1440p 853),
        // beside them, under the plate of the one fought; in a narrower frame under the own
        // plate, left of the tracker's column (over the end of the squad's plate, where
        // there is one, for its seconds).
        // (Under fingers the tracker leaves the corner to the thumb's buttons.)
        let thumb = if touch {
            crate::app::FINGER_COLUMN * s
        } else {
            0.0
        };
        let column = w - margin - thumb - if narrow { 190.0 * s } else { 200.0 * s } - 6.0 * s;
        let own = margin + 218.0 * s + 6.0 * s;
        let beside = 2.0 * (w * 0.5 - own).min(column - w * 0.5);
        let banner = if beside >= super::draw::BANNER_WIDE * s {
            let wide = beside.min(460.0 * s);
            let x = ((w - wide) * 0.5).round();
            let high = if low { 98.0 } else { 130.0 };
            Rect::new(x, 75.0 * s, wide, high * s)
        } else {
            Rect::new(margin, 84.0 * s, column - margin, 98.0 * s)
        };
        // The toasts have what the banner's room leaves of the right side: a long line of the
        // zone wraps there. (At 300 dots whatever the frame, one ran in under the unlock's
        // banner at 1440p.) In a narrow frame that is the tracker's column.
        let toast_x = (w - margin - 300.0 * s)
            .max(banner.x + banner.w + 6.0 * s)
            .round();
        let toast_w = w - margin - toast_x;
        let between = low && !touch;
        HudLayout {
            size,
            scale,
            card: Rect::centred(
                size,
                (620.0 * s).min(w - 2.0 * margin),
                (352.0 * s).min(h - 8.0 * s),
            ),
            banner,
            teach: Rect::new(margin, banner.y, w - 2.0 * margin, teach_foot - banner.y),
            // (Over the lesson's strip, where a low frame brings the two together.)
            prompt: (
                (w * 0.61).round(),
                (h * 0.59).round().min(teach_top - 26.0 * s),
            ),
            prompt_room: (
                if low {
                    chat.x + chat.w + 6.0 * s
                } else {
                    margin
                },
                if between {
                    toast_x - 6.0 * s
                } else {
                    w - margin
                },
            ),
            toasts: (!touch).then(|| {
                let foot = if low { teach_top - 4.0 * s } else { teach_foot };
                Rect::new(toast_x, toast_top, toast_w, foot - toast_top)
            }),
            chat,
            chat_top: 84.0 * s,
            corner: (!low && !touch).then_some((w - margin, h - margin)),
            low,
        }
    }

    /// The log keeps under the plates at the top left (`chat_top`): on a phone the squad's
    /// reached into it. With no `lesson` up it goes down into the strip's place; else it is
    /// cut to what is left, a row at least.
    pub(crate) fn log_under_squad(&mut self, lesson: bool) {
        let s = self.scale;
        let short = self.chat_top - self.chat.y;
        if short <= 0.0 {
            return;
        }
        let down = if lesson { 0.0 } else { short.min(30.0 * s) };
        let foot = self.chat.y + self.chat.h + down;
        self.chat.y = self.chat_top.min(foot - 20.0 * s);
        self.chat.h = foot - self.chat.y;
    }

    /// The view is from the own eyes: the prompt stands under the aim itself.
    pub(crate) fn first_person(mut self) -> HudLayout {
        self.prompt.0 = (self.size.0 * 0.5).round();
        self
    }
}
