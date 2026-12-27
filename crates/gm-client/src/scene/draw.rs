//! Over the world while a scene is watched (docs/SCENES.md 6): the two bars, the dark, the
//! scene's words, and the one thing that is not the picture, the way out of it. The bars
//! and the name are the rite's act's, as it drew them.

use gm_core::scene::WordStyle;

use super::Said;
use crate::id;
use crate::keys::{self, Platform};
use crate::notice::{Piece, pieces};
use crate::ui::{Canvas, Ink, LAYER_PLATES, Rect, Style, Ui};

/// Each bar is this share of the frame's height.
pub(crate) const BAR: f32 = 0.105;
/// A name is this much larger than a card's headline. (How far down the frame it stands is
/// its beat's `high`.)
const LARGE: f32 = 1.5;
/// Words come in over this long, and go over this long where the scene goes on after them.
const COME: f32 = 0.3;
const GO: f32 = 0.2;

/// From 0 to 1, slow at both ends.
fn ease(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// How much of a sentence is there, 0 to 1: it comes, stands for its seconds, and goes;
/// one that stands until the scene's end is whole until then (the dark closes over it).
pub(crate) fn there(said: &Said) -> f32 {
    let go = if said.to_the_end {
        1.0
    } else {
        ease((said.secs - said.since) / GO)
    };
    if !(0.0..said.secs).contains(&said.since) {
        return 0.0;
    }
    ease(said.since / COME) * go
}

/// The bars (`bars`: how far in, 0 to 1), the dark (0 to 1) and the words.
pub(crate) fn draw<C: Canvas>(ui: &mut Ui<'_, C>, bars: f32, dark: f32, words: &[Said]) {
    let (w, h) = ui.canvas.size();
    ui.canvas.layer(LAYER_PLATES);
    let bar = (h * BAR * bars).round();
    if bar > 0.0 {
        ui.canvas.rect(0.0, 0.0, w, bar, [0.0, 0.0, 0.0, 1.0]);
        ui.canvas.rect(0.0, h - bar, w, bar, [0.0, 0.0, 0.0, 1.0]);
    }
    if dark > 0.0 {
        ui.canvas.rect(0.0, 0.0, w, h, [0.0, 0.0, 0.0, dark]);
    }
    for said in words {
        let there = there(said);
        if there <= 0.0 || said.text.is_empty() {
            continue;
        }
        // A line stands under where a name stands, whether or not one is there.
        let name_y = (h * said.high).round();
        let under = name_y + ui.line_of(Style::Display) * LARGE + 6.0 * ui.scale;
        match said.style {
            WordStyle::Name => name(ui, said, there, name_y),
            WordStyle::Line | WordStyle::Says => line(ui, said, there, under),
        }
    }
}

/// A name, large and alone: bone as it comes, then gold. It stands on the world: a shade
/// behind it that has no edge, so that it is read over a light as over a dark wall.
fn name<C: Canvas>(ui: &mut Ui<'_, C>, said: &Said, there: f32, y: f32) {
    let (w, _) = ui.canvas.size();
    let s = ui.scale;
    let wide = ui.measure(Style::Display, &said.text) * LARGE;
    let line = ui.line_of(Style::Display) * LARGE;
    let x = ((w - wide) * 0.5).round();
    shade(
        ui,
        Rect::new(x - 40.0 * s, y - 10.0 * s, wide + 80.0 * s, line + 16.0 * s),
        there,
    );
    let ink = if ease(said.since / COME) < 0.5 {
        Ink::Bone
    } else {
        Ink::Gold
    };
    write(ui, LARGE, (Style::Display, ink), (x, y), said, there);
}

/// A line: what the scene says in a sentence, or what stands under a name.
fn line<C: Canvas>(ui: &mut Ui<'_, C>, said: &Said, there: f32, y: f32) {
    let (w, _) = ui.canvas.size();
    let s = ui.scale;
    let wide = ui.measure(Style::Head, &said.text);
    let high = ui.line_of(Style::Head);
    let x = ((w - wide) * 0.5).round();
    shade(
        ui,
        Rect::new(x - 28.0 * s, y - 6.0 * s, wide + 56.0 * s, high + 10.0 * s),
        there,
    );
    write(ui, 1.0, (Style::Head, Ink::Bone), (x, y), said, there);
}

/// The shade behind words, darkest in its middle.
fn shade<C: Canvas>(ui: &mut Ui<'_, C>, r: Rect, there: f32) {
    ui.canvas.layer(LAYER_PLATES);
    let steps = 12;
    for k in 0..steps {
        let part = k as f32 / steps as f32 * 0.5;
        ui.canvas.rect(
            r.x + r.w * part * 0.5,
            r.y + r.h * part,
            r.w * (1.0 - part),
            r.h * (1.0 - 2.0 * part),
            [0.0, 0.0, 0.0, 0.07 * there],
        );
    }
}

/// Words in the toolkit's own inks (a script reads them); going, they dim in two steps.
fn write<C: Canvas>(
    ui: &mut Ui<'_, C>,
    by: f32,
    (style, ink): (Style, Ink),
    at: (f32, f32),
    said: &Said,
    there: f32,
) {
    // (Coming in, a name is whole from the first: it changes its ink, as the rite's did.)
    let going = !said.to_the_end && said.secs - said.since < GO;
    let ink = match there {
        t if going && t < 0.33 => Ink::Off,
        t if going && t < 0.66 => Ink::Dim,
        _ => ink,
    };
    ui.text_by(by, (style, ink), at, &said.text);
}

/// The way out, at the right end of the lower bar: the key's cap (`key`, a `{k.NAME}`
/// token) and its word, small; under fingers the word on a button a finger high. Returns
/// where it is: a press there leaves the watching.
pub(crate) fn hint<C: Canvas>(
    ui: &mut Ui<'_, C>,
    (key, tap): (&str, &str),
    (style, platform): (keys::Style, Platform),
) -> Rect {
    let (w, h) = ui.canvas.size();
    let s = ui.scale;
    let bar = (h * BAR).round();
    let margin = 24.0 * s;
    if platform == Platform::Touch {
        // A finger high, and as much of the bar as it needs.
        let high = (44.0 * s).min(bar - 4.0 * s).max(ui.button_height());
        let wide = ui.measure(Style::Text, tap) + 36.0 * s;
        let r = Rect::new(
            (w - margin - wide).round(),
            (h - bar + (bar - high) * 0.5).round(),
            wide.round(),
            high.round(),
        );
        ui.button(id!("scene.leave"), r, tap);
        return r;
    }
    let mut run = pieces(key, style, platform);
    run.push(Piece::Words(tap.to_string()));
    let gap = 4.0 * s;
    let width_of = |ui: &Ui<'_, C>, piece: &Piece| match piece {
        Piece::Words(words) => ui.measure(Style::Small, words),
        Piece::Cap(cap) => ui.cap_width(cap),
    };
    let wide: f32 = run.iter().map(|p| width_of(ui, p) + gap).sum::<f32>() - gap;
    let high = 16.0 * s;
    let top = (h - bar + (bar - high) * 0.5).round();
    let r = Rect::new((w - margin - wide).round(), top, wide.round(), high);
    let mut x = r.x;
    for piece in &run {
        x += match piece {
            Piece::Words(words) => {
                let drop = crate::notice::drop_in(ui, Style::Small, high);
                ui.text(Style::Small, Ink::Dim, x, top + drop, words)
            }
            Piece::Cap(cap) => ui.keycap_in_game(x, top, cap),
        } + gap;
    }
    // (As wide as a pointer finds: the words' own height is a thin thing to press.)
    Rect::new(r.x - 8.0 * s, r.y - 8.0 * s, r.w + 16.0 * s, r.h + 16.0 * s)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn said(since: f32, secs: f32, to_the_end: bool) -> Said {
        Said {
            style: WordStyle::Name,
            text: "Break Armor".into(),
            since,
            secs,
            to_the_end,
            high: gm_core::scene::WORDS_HIGH,
        }
    }

    #[test]
    fn words_come_stand_and_go_and_stand_to_the_end_under_the_dark() {
        assert_eq!(there(&said(-0.1, 1.0, false)), 0.0);
        assert_eq!(there(&said(0.0, 1.0, false)), 0.0);
        assert_eq!(there(&said(0.5, 1.0, false)), 1.0);
        let going = there(&said(0.9, 1.0, false));
        assert!(going > 0.0 && going < 1.0);
        assert_eq!(there(&said(1.0, 1.0, false)), 0.0);
        // The rite's name stands until the act is over: the dark takes it, not a fade.
        assert_eq!(there(&said(1.85, 1.9, true)), 1.0);
        assert_eq!(there(&said(1.9, 1.9, true)), 0.0);
    }
}
