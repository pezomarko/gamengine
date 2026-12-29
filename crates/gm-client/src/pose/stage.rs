//! The bench's screen while a take of his whole body is on it: the bars and the panel have the
//! take in them, and none of the buttons that set a table's rows. Where the bodies and the film
//! stand is [`super::panel`]'s, as ever.

use super::acted::Mark;
use super::desk::Desk;
use super::panel::{BAR, fitting, ink_of, keyed, playing, short_line};
use super::posing::Asks;
use crate::id;
use crate::ui::{
    BUTTON, Canvas, EDGE, FOCUS, Id, Ink, LAYER_INK, LAYER_PLATES, Rect, Row, Style, TEXT, Ui,
    UiInput, WELL,
};

/// What the hand holds of the time line, between frames.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Held {
    #[default]
    Nothing,
    Cursor,
    /// A mark, and how far from its middle it was taken, pixels.
    Mark(Mark, f32),
}

/// The strip under the top bar: whose movement is on the body.
pub fn strip<C: Canvas>(ui: &mut Ui<'_, C>, desk: &mut Desk, r: Rect) {
    let s = ui.scale;
    ui.canvas.layer(LAYER_PLATES);
    ui.canvas.rect(r.x, r.y, r.w, r.h, BAR);
    let mut row = Row::new(
        Rect::new(
            r.x + 8.0 * s,
            r.y + 4.0 * s,
            r.w - 16.0 * s,
            ui.button_height(),
        ),
        6.0 * s,
    );
    let away = row.take_right(104.0 * s);
    let [first, more] = desk.words_of_acted();
    let room = row.rest();
    ui.text(Style::Head, Ink::Gold, room.x, room.y + 2.0 * s, &first);
    let line = ui.line_of(Style::Small);
    let mut left = more.as_str();
    for i in 0..2 {
        let (now, rest) = short_line(ui, left, r.w - 16.0 * s);
        let now = if i == 1 {
            fitting(ui, left, r.w - 16.0 * s)
        } else {
            now
        };
        let y = r.y + 7.0 * s + room.h + line * i as f32;
        ui.text(Style::Small, Ink::Dim, r.x + 8.0 * s, y, &now);
        left = rest;
    }
    if ui.button(id!("pose.take.close"), away, "Close the take") {
        desk.close_take();
    }
}

/// The right side: which take it is, where it begins and ends, and what is to be known of it.
pub fn told<C: Canvas>(ui: &mut Ui<'_, C>, desk: &mut Desk, r: Rect) {
    let s = ui.scale;
    let inner = ui.panel(r, "");
    let Some((name, t, marked)) = desk.acted().map(|a| {
        let marked = a.take.marks != a.take.moves;
        (a.take.name.clone(), a.t, marked)
    }) else {
        return;
    };
    let mut y = inner.y;
    let say = |ui: &mut Ui<'_, C>, y: f32, style: Style, ink: Ink, words: &str| {
        y + ui.words(style, ink, Rect::new(inner.x, y, inner.w, 0.0), words)
    };
    y = say(ui, y, Style::Head, Ink::Gold, "Your whole body, filmed") + 2.0 * s;
    y = say(ui, y, Style::Text, Ink::Bone, &name) + 8.0 * s;
    let h = ui.button_height();
    let two = |y: f32| {
        let row = Rect::new(inner.x, y, inner.w, h);
        [0, 1].map(|i| Row::new(row, 6.0 * s).split(2)[i])
    };
    let words = "Cut it to what you want of it: drag the two gold marks under the picture, or put \
                 one where you stand.";
    y = say(ui, y, Style::Small, Ink::Dim, words) + 4.0 * s;
    let [a, b] = two(y);
    for (at, id, words, cap, which) in [
        (a, id!("pose.mark.start"), "Starts here", "I", Mark::Start),
        (b, id!("pose.mark.end"), "Ends here", "O", Mark::End),
    ] {
        if keyed(ui, id, at, words, cap, true) {
            desk.mark(which, t);
            desk.keep_marks();
        }
    }
    y += h + 4.0 * s;
    let off = (!marked).then_some("The marks are where the film has them");
    let at = Rect::new(inner.x, y, inner.w, h);
    if ui.button_or(id!("pose.mark.back"), at, "As the film was read", off) {
        desk.unmark();
    }
    y += h + 10.0 * s;
    y = own(ui, desk, inner, y);
    if desk.acted().is_none() {
        return;
    }
    for words in desk.told_of_acted() {
        y = say(ui, y, Style::Text, Ink::Dim, &words) + 7.0 * s;
    }
}

/// What makes the take a movement that can be set, and what that is. Where the weapon has one of its
/// own already it is asked first. Where the next thing goes.
fn own<C: Canvas>(ui: &mut Ui<'_, C>, desk: &mut Desk, inner: Rect, y: f32) -> f32 {
    let (s, h) = (ui.scale, ui.button_height());
    let at = Rect::new(inner.x, y, inner.w, h);
    let under = |y: f32| Rect::new(inner.x, y, inner.w, 0.0);
    if desk.posing.asks == Some(Asks::Film) {
        let words = "The weapon has a movement of its own for this already. Put this one in its \
                     place? Undo brings the other back.";
        let y = y + ui.words(Style::Small, Ink::Gold, under(y), words) + 4.0 * s;
        let row = Rect::new(inner.x, y, inner.w, h);
        let [a, b] = [0, 1].map(|i| Row::new(row, 6.0 * s).split(2)[i]);
        if ui.button(id!("pose.take.own.yes"), a, "Put it there") {
            desk.make_of_take();
        } else if ui.button(id!("pose.take.own.no"), b, "Keep it") {
            desk.posing.asks = None;
        }
        return y + h + 10.0 * s;
    }
    let (words, why) = match desk.makes_of_take() {
        Ok(words) => (words, None),
        Err(why) => ("Make it the weapon's own".to_string(), Some(why)),
    };
    let words = ui.fit_text(at.w - 10.0 * s, &words);
    if ui.button_lead(&id!("pose.take.own"), at, &words, why.as_deref()) {
        match desk.has_own_of_take() {
            true => desk.posing.asks = Some(Asks::Film),
            false => desk.make_of_take(),
        }
    }
    let words = why.unwrap_or_else(|| {
        "What is between the two marks, with keys to correct it by: stop it anywhere, drag a joint. \
         The film goes on under them."
            .into()
    });
    let y = y + h + 3.0 * s;
    y + ui.words(Style::Small, Ink::Dim, under(y), &words) + 8.0 * s
}

/// The time line in seconds, with the two marks, and what plays it.
pub fn bottom<C: Canvas>(
    ui: &mut Ui<'_, C>,
    input: &UiInput,
    desk: &mut Desk,
    r: Rect,
    held: &mut Held,
) {
    let s = ui.scale;
    ui.canvas.layer(LAYER_PLATES);
    ui.canvas.rect(r.x, r.y, r.w, r.h, BAR);
    let h = ui.button_height();
    let mut row = Row::new(
        Rect::new(8.0 * s, r.y + 6.0 * s, r.w - 16.0 * s, h),
        6.0 * s,
    );
    playing(ui, desk, &mut row);
    if desk.table.changed() {
        let save = row.take_right(110.0 * s);
        if ui.button_lead_key(&id!("pose.save"), save, "Save", "Ctrl S", None) {
            desk.save();
        }
        let room = row.rest();
        let words = format!("Your tables, not saved yet: {}", desk.changes());
        let words = fitting(ui, &words, room.w - 12.0 * s);
        let y = room.y + (room.h - ui.line_of(Style::Small)) * 0.5;
        ui.text(Style::Small, Ink::Gold, room.x + 6.0 * s, y, &words);
    }
    let left = r.x + 84.0 * s;
    let line = Rect::new(
        left,
        r.y + 6.0 * s + h + 24.0 * s,
        r.w - left - 20.0 * s,
        18.0 * s,
    );
    track(ui, input, desk, line, held);
    let y = r.y + r.h - 13.0 * s;
    let help = "Space: play   Left, Right: a frame (Shift: to the next mark)   I, O: it starts, it \
                ends here   G: yours, the game's   C: seen as filmed   W: another weapon   2: \
                another body";
    match desk.said.0.is_empty() {
        true => ui.text(Style::Small, Ink::Dim, 8.0 * s, y, help),
        false => {
            let said = fitting(ui, &desk.said.0, r.w - 16.0 * s);
            ui.text(Style::Small, ink_of(desk.said_news()), 8.0 * s, y, &said)
        }
    };
}

fn track<C: Canvas>(
    ui: &mut Ui<'_, C>,
    input: &UiInput,
    desk: &mut Desk,
    r: Rect,
    held: &mut Held,
) {
    let s = ui.scale;
    let Some((long, (from, to))) = desk.acted().map(|a| (a.take.long(), a.take.marks)) else {
        return;
    };
    let x_of = |t: f32| r.x + r.w * t / long.max(1e-3);
    let t_of = |x: f32| (x - r.x) / r.w.max(1.0) * long;
    ui.canvas.layer(LAYER_PLATES);
    ui.canvas.rect(r.x, r.y, r.w, r.h, WELL);
    ui.canvas
        .rect(x_of(from), r.y, x_of(to) - x_of(from), r.h, BUTTON);
    // A line and a number at each half second; for a long one at each second.
    let step = if long > 9.0 { 1.0 } else { 0.5 };
    for i in 0..=(long / step) as usize {
        let t = i as f32 * step;
        ui.canvas.rect(x_of(t), r.y + r.h, s, 4.0 * s, EDGE);
        let words = format!("{t:.1} s");
        let w = ui.measure(Style::Small, &words);
        let at = (x_of(t) - w * 0.5).max(r.x).min(r.x + r.w - w).round();
        ui.text(Style::Small, Ink::Dim, at, r.y + r.h + 5.0 * s, &words);
    }
    let _ = ui.pressed_on(&id!("pose.time"), r, "Time");
    let mut on = None;
    let marks = [
        (Mark::Start, "start", from, "Starts"),
        (Mark::End, "end", to, "Ends"),
    ];
    for (which, key, t, words) in marks {
        let x = x_of(t);
        let body = Rect::new(x - 6.0 * s, r.y - 4.0 * s, 12.0 * s, r.h + 8.0 * s);
        let picked = matches!(held, Held::Mark(m, _) if *m == which);
        let spot = ui.spot(&Id::of("pose.mark.at", key), body, words, picked);
        if spot.hot {
            on = Some((which, input.cursor.0 - x));
        }
        ui.canvas.layer(LAYER_INK);
        let ink = if picked || spot.hot { TEXT } else { FOCUS };
        ui.canvas
            .rect((x - 2.0 * s).round(), body.y, 4.0 * s, body.h, ink);
        let words = format!("{words} {t:.2}");
        let w = ui.measure(Style::Small, &words);
        // (Each on its own side of its mark: they never lie on one another.)
        let at = match which {
            Mark::Start => (x + 2.0 * s - w).max(r.x - 60.0 * s),
            Mark::End => (x - 2.0 * s).min(r.x + r.w + 12.0 * s - w),
        };
        ui.text(Style::Small, Ink::Gold, at.round(), r.y - 15.0 * s, &words);
    }
    if input.pressed {
        *held = match on {
            Some((which, off)) => Held::Mark(which, off),
            None if r.contains(input.cursor) => Held::Cursor,
            None => Held::Nothing,
        };
    }
    let at = t_of(input.cursor.0);
    match *held {
        Held::Nothing => {}
        Held::Cursor => desk.stand_acted(at),
        Held::Mark(which, off) => {
            // (The body stands in the moment the mark is put to: he sees what he cuts at.)
            let t = t_of(input.cursor.0 - off);
            desk.mark(which, t);
            let marks = desk.acted().map(|a| a.take.marks);
            let marks = marks.unwrap_or_default();
            let there = if which == Mark::Start {
                marks.0
            } else {
                marks.1
            };
            desk.stand_acted(there);
        }
    }
    if !input.down {
        if matches!(held, Held::Mark(..)) {
            desk.keep_marks();
        }
        *held = Held::Nothing;
    }
    let now = desk.acted().map_or(0.0, |a| a.t);
    let x = x_of(now).round();
    ui.canvas.layer(LAYER_INK);
    ui.canvas
        .rect(x - s, r.y - 3.0 * s, 2.0 * s, r.h + 6.0 * s, TEXT);
    let words = format!("{now:.2} s");
    ui.text(Style::Text, Ink::Bone, 8.0 * s, r.y + 2.0 * s, &words);
}
