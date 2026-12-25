//! What the game says at its moments (CLIENT.md 4.8): the cards, on paper, in the card lane
//! of the notices (`notice.rs`), and the banner of an unlock.
//!
//! | Moment | Said by |
//! |---|---|
//! | a stage passed beside others, or not passed | the result card (`result.rs`) |
//! | a stage passed alone whose pass opens a cell | the unlock banner (`unlock.rs`) |
//! | the own death | the death card (`death.rs`); in the arena one line, a toast |
//! | the altar | the rite's card (`rite.rs`), then a banner |
//! | the first coming in with a lent squad | the squad's card (`squad.rs`) |
//!
//! A card is facts, made once from the zone's message (`app/moments.rs`), and a function
//! that draws them; it decides nothing and computes no number the zone did not send. While
//! one has the slot it has the pointer and the keys. It is answered by its buttons, by Enter
//! and by Escape, and by nothing before it has been up for half a second: the blow that won
//! the fight is not an answer.

use crate::keys;
use crate::notice::{Card, Frame};
use crate::ui::{self, Canvas, Ink, Rect, Style, Ui};

pub(crate) mod death;
pub(crate) mod later;
pub(crate) mod pay;
pub(crate) mod result;
pub(crate) mod rite;
pub(crate) mod squad;
#[cfg(test)]
mod tests;
pub(crate) mod unlock;

pub(crate) use death::{Blow, Blows, Rise, Who};

/// How long a card is up before a press or a key answers it.
pub(crate) const ARM_SECS: f32 = 0.5;

/// A card's breadth and what it keeps clear inside its edge, in dots (mockups 08 and 09).
const WIDE: f32 = 450.0;
const PAD: (f32, f32) = (18.0, 12.0);
/// The gold button's height, and a plain one's beside it.
const LEAD_H: f32 = 30.0;
const PLAIN_H: f32 = 24.0;

/// What makes the lanes' 45% of dimming the 72% behind a card.
const DEEPER: [f32; 4] = [0.0037, 0.0024, 0.0018, 0.49];

/// What a card asks of the client.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CardAction {
    None,
    /// It was answered: it goes.
    Done,
    /// It was answered, and the window this action opens is wanted.
    Open(keys::Action),
    /// The rite is to be performed, the Essence waking in this item (`None`: in none). The
    /// card stays for the zone's answer.
    Bind(Option<i64>),
}

/// A card's facts.
pub(crate) enum Body {
    Result(Box<result::Facts>),
    Death(Box<death::Facts>),
    Rite(Box<rite::Facts>),
    Squad(squad::Facts),
}

impl Body {
    /// The screen's name while the card is up (`wait screen death`).
    fn name(&self) -> &'static str {
        match self {
            Body::Result(_) => "result",
            Body::Death(_) => "death",
            Body::Rite(_) => "rite",
            Body::Squad(_) => "squad",
        }
    }
}

struct Held {
    card: Card,
    body: Body,
    /// When it was first drawn, in the frames' own seconds.
    since: Option<f32>,
}

/// The cards that are up or wait for the slot, by the handle the notices gave each.
#[derive(Default)]
pub(crate) struct Cards {
    held: Vec<Held>,
}

impl Cards {
    /// The facts of a card the notices took (`Notices::card`). A card that is there keeps
    /// what it says.
    pub(crate) fn hold(&mut self, card: Card, body: Body) {
        if !self.held.iter().any(|h| h.card == card) {
            self.held.push(Held {
                card,
                body,
                since: None,
            });
        }
    }

    /// The result cards, up or waiting: what a pass opened, and why its coin went elsewhere,
    /// is told a moment after its verdict and belongs on its card.
    pub(crate) fn results(&mut self) -> impl Iterator<Item = &mut result::Facts> {
        self.held.iter_mut().filter_map(|h| match &mut h.body {
            Body::Result(facts) => Some(&mut **facts),
            _ => None,
        })
    }

    /// The card of a result of `stage`, up or waiting for the slot.
    pub(crate) fn result_of(&self, stage: &str) -> Option<Card> {
        let of = |h: &&Held| matches!(&h.body, Body::Result(facts) if facts.stage == stage);
        self.held.iter().find(of).map(|h| h.card)
    }

    /// The stage a result's card is about, by its key.
    pub(crate) fn stage_of(&self, card: Card) -> Option<&str> {
        self.held.iter().find_map(|h| match &h.body {
            Body::Result(facts) if h.card == card => Some(facts.stage.as_str()),
            _ => None,
        })
    }

    /// The cell of the bar (a bit of `opens`) that `card` told of.
    pub(crate) fn opened(&self, card: Card) -> Option<u8> {
        let held = self.held.iter().find(|h| h.card == card)?;
        match &held.body {
            Body::Result(facts) => facts.unlock.as_ref().map(|u| u.cell),
            Body::Death(_) | Body::Rite(_) | Body::Squad(_) => None,
        }
    }

    /// The rite's card, with its handle.
    pub(crate) fn rite(&mut self) -> Option<(Card, &mut rite::Facts)> {
        self.held.iter_mut().find_map(|h| match &mut h.body {
            Body::Rite(facts) => Some((h.card, &mut **facts)),
            _ => None,
        })
    }

    /// The death card, up or waiting.
    pub(crate) fn death(&mut self) -> Option<&mut death::Facts> {
        self.held.iter_mut().find_map(|h| match &mut h.body {
            Body::Death(facts) => Some(&mut **facts),
            _ => None,
        })
    }

    /// What the screen is called while `card` has the slot.
    pub(crate) fn name(&self, card: Card) -> Option<&'static str> {
        self.held
            .iter()
            .find(|h| h.card == card)
            .map(|h| h.body.name())
    }

    /// The card was answered, or its zone was left.
    pub(crate) fn forget(&mut self, card: Card) {
        self.held.retain(|h| h.card != card);
    }

    /// Every card held: its zone was left.
    pub(crate) fn all(&self) -> Vec<Card> {
        self.held.iter().map(|h| h.card).collect()
    }

    pub(crate) fn clear(&mut self) {
        self.held.clear();
    }

    /// Draw the card that has the slot, in the middle of it. One nobody holds the facts of
    /// is done.
    pub(crate) fn frame<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        card: Card,
        slot: Rect,
        f: &Frame<'_>,
    ) -> CardAction {
        let Some(held) = self.held.iter_mut().find(|h| h.card == card) else {
            return CardAction::Done;
        };
        // Behind a card the world is darker than behind a window (the skin's `shade_deep`,
        // laid over the lanes' own dimming): the HUD's plates are not what is read now.
        let (w, h) = ui.size();
        ui.canvas.layer(ui::LAYER_PLATES);
        ui.canvas.rect(0.0, 0.0, w, h, DEEPER);
        ui.canvas.layer(ui::LAYER_INK);
        let since = *held.since.get_or_insert(f.time);
        let armed = f.time - since >= ARM_SECS;
        match &mut held.body {
            Body::Result(facts) => result::draw(facts, ui, slot, f, armed),
            Body::Death(facts) => death::draw(facts, ui, slot, f, armed),
            Body::Rite(facts) => rite::draw(facts, ui, slot, f, armed),
            Body::Squad(facts) => squad::draw(facts, ui, slot, f, armed),
        }
    }
}

// ---------- the pieces the cards share ----------

/// The card `high` pixels tall in the middle of its slot, on paper; hands back the room
/// inside its edge.
fn paper<C: Canvas>(ui: &mut Ui<'_, C>, slot: Rect, wide: f32, high: f32) -> Rect {
    let s = ui.scale;
    let h = (high + 2.0 * PAD.1 * s).min(slot.h);
    let r = slot.centre_in((wide * s).min(slot.w), h.round());
    let r = Rect::new(r.x.round(), r.y.round(), r.w, r.h);
    ui.paper(r);
    Rect::new(
        r.x + PAD.0 * s,
        r.y + PAD.1 * s,
        r.w - 2.0 * PAD.0 * s,
        r.h - 2.0 * PAD.1 * s,
    )
}

/// How high `draw` comes out from the top of a card, `wide` dots of card across: drawn
/// into nothing, on paper.
fn height<C: Canvas>(
    ui: &mut Ui<'_, C>,
    slot: Rect,
    wide: f32,
    draw: impl FnOnce(&mut Ui<'_, C>, Rect) -> f32,
) -> f32 {
    let s = ui.scale;
    let room = (wide * s).min(slot.w) - 2.0 * PAD.0 * s;
    let was = ui.set_ground(ui::Ground::Paper);
    let mut high = 0.0;
    ui.dry_run(|ui| high = draw(ui, Rect::new(0.0, 0.0, room, 1.0e5)));
    ui.set_ground(was);
    high
}

/// The red line over the title and the title in the headline's face, a fixed string of the
/// words table (a headline too wide for the room is a title). Returns the height.
fn head<C: Canvas>(ui: &mut Ui<'_, C>, r: Rect, over: &str, title: &str) -> f32 {
    let mut y = r.y;
    if !over.is_empty() {
        ui.text(Style::Text, Ink::Gold, r.x, y, over);
        y += ui.line_of(Style::Text);
    }
    let style = if ui.measure(Style::Display, title) <= r.w {
        Style::Display
    } else {
        Style::Title
    };
    ui.text(style, Ink::Bone, r.x, y, title);
    y + ui.line_of(style) - r.y
}

/// A mark of the skin at a card's head, white in the atlas, in the paper's ink.
fn mark<C: Canvas>(ui: &mut Ui<'_, C>, at: Rect, piece: &str, ink: Ink) {
    let ink = ui::ink_of(ink, ui::Ground::Paper);
    ui.canvas.layer(ui::LAYER_INK);
    ui.canvas.image(at.x, at.y, at.w, at.h, piece, ink);
}

/// A rule across `r` at `y` with its room over and under it. Returns where what follows
/// begins.
fn rule<C: Canvas>(ui: &mut Ui<'_, C>, r: Rect, y: f32) -> f32 {
    let s = ui.scale;
    ui.rule(Rect::new(r.x, (y + 4.0 * s).round(), r.w, s));
    y + 9.0 * s
}

/// `text` in the middle of `r`'s width, the top of its line at `y`.
fn middle<C: Canvas>(ui: &mut Ui<'_, C>, style: Style, ink: Ink, r: Rect, y: f32, text: &str) {
    let x = (r.x + (r.w - ui.measure(style, text)) * 0.5).round();
    ui.text(style, ink, x, y, text);
}

/// A sentence with its `{k.action}` tokens drawn as key caps, wrapped at words to `r`'s
/// width. Returns its height. (On a finger's device a sentence that names a key has a form
/// of its own: its caller picks it.)
fn sentence<C: Canvas>(ui: &mut Ui<'_, C>, ink: Ink, r: Rect, text: &str, f: &Frame<'_>) -> f32 {
    let s = ui.scale;
    let gap = ui.measure(Style::Text, " ").max(3.0 * s);
    let row = ui.line_of(Style::Text).max(17.0 * s);
    let drop = crate::notice::drop_in(ui, Style::Text, row);
    let (mut x, mut y) = (r.x, r.y);
    let mut words = String::new();
    // The words gathered so far on this row are drawn as one text (one line on the record).
    let flush = |ui: &mut Ui<'_, C>, words: &mut String, x: &mut f32, y: f32| {
        if !words.is_empty() {
            *x += ui.text(Style::Text, ink, *x, y + drop, words) + gap;
            words.clear();
        }
    };
    for piece in crate::notice::pieces(text, f.keys, f.platform) {
        match piece {
            crate::notice::Piece::Words(run) => {
                for word in run.split_whitespace() {
                    let with = if words.is_empty() {
                        word.to_string()
                    } else {
                        format!("{words} {word}")
                    };
                    if x + ui.measure(Style::Text, &with) > r.x + r.w && x + 1.0 > r.x {
                        flush(ui, &mut words, &mut x, y);
                        (x, y) = (r.x, y + row);
                        words = word.to_string();
                    } else {
                        words = with;
                    }
                }
            }
            crate::notice::Piece::Cap(cap) => {
                flush(ui, &mut words, &mut x, y);
                let wide = crate::notice::cap_width(ui, &cap);
                if x + wide > r.x + r.w {
                    (x, y) = (r.x, y + row);
                }
                x += ui.keycap(x, y + ((row - 16.0 * s) * 0.5).round(), &cap) + gap;
            }
        }
    }
    flush(ui, &mut words, &mut x, y);
    y + row - r.y
}

/// The gold button at the right of the foot `r`, as wide as its words, with the cap of the
/// key that presses it (none under a finger). `off` is why it cannot be pressed now.
fn lead<C: Canvas>(
    ui: &mut Ui<'_, C>,
    id: &ui::Id,
    foot: &mut Rect,
    words: &str,
    off: Option<&str>,
) -> bool {
    let s = ui.scale;
    let cap = (!ui.touch).then_some(ENTER);
    let mut wide = ui.measure(Style::Head, words) + 28.0 * s;
    if let Some(cap) = cap {
        wide += crate::notice::cap_width(ui, cap) + 5.0 * s;
    }
    let at = foot.cut_right(wide.max(96.0 * s).round());
    foot.cut_right(6.0 * s);
    let at = Rect::new(at.x, foot.y, at.w, LEAD_H * s);
    match cap {
        Some(cap) => ui.button_lead_key(id, at, words, cap, off),
        None => ui.button_lead(id, at, words, off),
    }
}

/// A plain button at the right of what is left of the foot, or at its left; with a cap
/// where a key does the same.
fn plain<C: Canvas>(
    ui: &mut Ui<'_, C>,
    id: &ui::Id,
    foot: &mut Rect,
    left: bool,
    words: &str,
    cap: &str,
    off: Option<&str>,
) -> bool {
    let s = ui.scale;
    let capped = !cap.is_empty() && !ui.touch;
    let mut wide = ui.measure(Style::Text, words) + 20.0 * s;
    if capped {
        wide += crate::notice::cap_width(ui, cap) + 5.0 * s;
    }
    let wide = wide.round();
    let at = if left {
        foot.cut_left(wide)
    } else {
        foot.cut_right(wide)
    };
    if left {
        foot.cut_left(6.0 * s);
    } else {
        foot.cut_right(6.0 * s);
    }
    let y = foot.y + ((LEAD_H - PLAIN_H) * 0.5 * s).round();
    let at = Rect::new(at.x, y, at.w, PLAIN_H * s);
    if capped {
        ui.button_key(id, at, words, cap, off)
    } else {
        ui.button_or(id.clone(), at, words, off)
    }
}

/// The caps of the two keys every card answers to: the screens' own, not the game's.
const ENTER: &str = keys::cap_of(keys::Input::Key(winit::keyboard::KeyCode::Enter));
const ESCAPE: &str = keys::cap_of(keys::Input::Key(winit::keyboard::KeyCode::Escape));

/// Why a button is off before the card is armed: nothing is said, it is over in a blink.
const fn unarmed(armed: bool) -> Option<&'static str> {
    if armed { None } else { Some("") }
}
