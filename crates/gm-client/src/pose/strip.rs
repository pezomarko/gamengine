//! The strip over the bodies: which movement is played by what is looked at, whose legs
//! carry it, and what can be done with a movement of one's own. What the choices mean is said
//! beside them.

use super::chooser::{Asks, Chooser};
use super::desk::{Desk, What};
use super::own::PLANTED;
use super::panel::BAR;
use super::plays::{Kind, Who};
use crate::id;
use crate::ui::{Canvas, Id, Ink, LAYER_PLATES, Rect, Row, Style, Ui};

/// Its height, dots.
pub const HIGH: f32 = 72.0;

/// The strip drawn; what was pressed opens a list.
pub fn frame<C: Canvas>(ui: &mut Ui<'_, C>, desk: &mut Desk, r: Rect) -> Option<Asks> {
    let s = ui.scale;
    ui.canvas.layer(LAYER_PLATES);
    ui.canvas.rect(r.x, r.y, r.w, r.h, BAR);
    let h = ui.button_height();
    let mut row = Row::new(
        Rect::new(r.x + 8.0 * s, r.y + 3.0 * s, r.w - 16.0 * s, h),
        6.0 * s,
    );
    let mut asks = None;
    let shown = desk.strikes().cloned();
    let loose = shown.as_ref().and_then(|m| match &m.player.who {
        Who::Nobody(key) => Some(key.clone()),
        _ => None,
    });
    let new = row.take_right(104.0 * s);
    let who = match (&shown, &loose) {
        (_, Some(_)) => "Nobody plays it: pick who".into(),
        _ => String::new(),
    };
    // (What the weapon does is picked by name at the left; who plays a movement of his, here.)
    if let Some(key) = &loose
        && cut_button(ui, id!("pose.who"), row.take(160.0 * s), &who, None)
    {
        asks = Some(Asks::Give(key.clone()));
    }
    let plays = match &shown {
        Some(m) if !m.name.is_empty() => format!("Plays: {}", desk.words_of_play(m)),
        Some(m) => format!("Plays {}", desk.words_of_play(m)),
        None if desk.what == What::Guard => "Plays: the guard set here".into(),
        None => "Plays: -".into(),
    };
    let player = desk.player().is_some() && loose.is_none();
    let off = match (player, desk.leads()) {
        (false, _) => Some("Pick who plays it first"),
        (_, false) => Some("What the left arm wears plays recorded movements alone"),
        _ => None,
    };
    if cut_button(ui, id!("pose.plays"), row.take(178.0 * s), &plays, off) {
        asks = Some(Asks::Plays);
    }
    let legs = row.rest();
    let side = legs.h;
    let off = match (player && shown.is_some(), desk.what) {
        (true, _) => None,
        (_, What::Guard) => Some(
            "This guard stands on the body's own legs. New from this makes one whose legs can be \
             picked",
        ),
        _ => Some("The legs are a blow's, a cast's or a guard's: pick one in the list at the left"),
    };
    let before = Rect::new(legs.x, legs.y, side, side);
    let after = Rect::new(legs.x + legs.w - side, legs.y, side, side);
    let middle = Rect::new(legs.x + side, legs.y, legs.w - 2.0 * side, side);
    let words = shown.as_ref().map_or("-".into(), |m| desk.words_of_legs(m));
    if cut_button(
        ui,
        id!("pose.stands"),
        middle,
        &format!("Legs: {words}"),
        off,
    ) {
        asks = Some(Asks::Legs);
    }
    for (at, id, mark, by) in [
        (before, id!("pose.stands.minus"), "‹", -1),
        (after, id!("pose.stands.plus"), "›", 1),
    ] {
        if ui.button_or(id, at, mark, off.map(|_| "")) {
            desk.next_legs(by);
        }
    }
    if ui.button_or(
        id!("pose.new"),
        new,
        "New from this",
        desk.begins_as().err(),
    ) {
        asks = Some(Asks::New);
    }
    let low = Rect::new(r.x + 8.0 * s, r.y + 6.0 * s + h, r.w - 16.0 * s, h);
    own(ui, desk, low).or(asks)
}

/// The second row: what the choices give, and what is done with the movement itself.
fn own<C: Canvas>(ui: &mut Ui<'_, C>, desk: &mut Desk, r: Rect) -> Option<Asks> {
    let s = ui.scale;
    let mut asks = None;
    let movement = desk.movement();
    let witness = desk.told_of_witness();
    let whole = r;
    let mut r = r;
    if witness.is_none() {
        let used = super::points::make_here(ui, desk, r);
        r.cut_left(if used > 0.0 { used + 8.0 * s } else { 0.0 });
    }
    if desk.poses() {
        return None;
    }
    // (What it is, in two lines under all that is pressed.)
    let under = Rect::new(whole.x, r.y + r.h + 3.0 * s, whole.w, 0.0);
    let mut row = Row::new(r, 6.0 * s);
    if witness.is_some() {
        let at = row.take_right(110.0 * s);
        if ui.button(id!("pose.show.back"), at, "Back to the carry") {
            desk.leave_witness();
        }
    }
    if let Some(key) = &movement {
        let off = desk.kept(key);
        let at = row.take_right(76.0 * s);
        if ui.button_or(id!("pose.take_away"), at, "Take away", off) {
            desk.take_away();
        }
        let at = row.take_right(60.0 * s);
        if ui.button_or(id!("pose.rename"), at, "Rename", off) {
            asks = Some(Asks::Rename);
        }
    }
    if !desk.is_the_game_s() {
        let at = row.take_right(96.0 * s);
        if ui.button(id!("pose.give_back"), at, "Give it back") {
            desk.give_back();
        }
    }
    let room = under;
    let line = ui.line_of(Style::Small);
    for (i, words) in witness
        .unwrap_or_else(|| told(desk))
        .into_iter()
        .enumerate()
    {
        let words = super::panel::fitting(ui, &words, room.w);
        let y = room.y - 1.0 * s + line * i as f32;
        ui.text(Style::Small, Ink::Dim, room.x, y, &words);
    }
    asks
}

/// Two lines: what is played, and what the legs are.
fn told(desk: &Desk) -> [String; 2] {
    let Some(m) = desk.strikes() else {
        return [
            "New from this: a pose or a movement of your own, begun as a copy of what you see."
                .into(),
            "Then pick which blow or spell plays it.".into(),
        ];
    };
    let first = match (desk.movement(), &m.player.who) {
        (Some(_), Who::Nobody(_)) => {
            "Yours. Shown at a plain blow's times until somebody plays it.".into()
        }
        (Some(key), _) => format!(
            "{}: played by {}.",
            desk.name_of(&key),
            desk.played_by(&key).join(", ")
        ),
        (None, _) => {
            "Recorded: its moments are not set here. New from this begins one that is.".into()
        }
    };
    // (Why it is not seen has a line of its own, before what the legs are.)
    if let Some(why) = desk.not_seen() {
        let mut letters = why.chars();
        let begins = letters.next().map(|c| c.to_ascii_uppercase());
        let why: String = begins.into_iter().chain(letters).collect();
        return [first, format!("{why}.")];
    }
    let left = match m.player.kind {
        Kind::Cast if desk.stops() < 0.99 => {
            " Let go as the spell leaves (the dark part is not seen)."
        }
        Kind::Guard => " Held between the moments 1 and 2.",
        _ => "",
    };
    let legs = m.legs.is_some_and(|i| desk.is_clip(i, PLANTED));
    let legs = match (legs, m.name.is_empty()) {
        (true, _) => "Legs planted: hips and legs stand, nothing else changes.",
        (_, true) => "Legs: the hips and the legs alone; arms and head stay the recorded one's.",
        _ => "Legs: the hips and the legs alone; arms, body and head are the movement's.",
    };
    [
        format!("{first}{left}"),
        format!("{legs} On the run they are the stride's."),
    ]
}

/// A button whose words are cut to it.
fn cut_button<C: Canvas>(
    ui: &mut Ui<'_, C>,
    id: Id,
    r: Rect,
    words: &str,
    off: Option<&str>,
) -> bool {
    let words = ui.fit_text(r.w - 10.0 * ui.scale, words);
    ui.button_or(id, r, &words, off)
}

/// A list opened by what was pressed.
pub fn opened(asks: Option<Asks>, desk: &Desk) -> Option<Chooser> {
    asks.map(|asks| Chooser::new(asks, desk))
}
