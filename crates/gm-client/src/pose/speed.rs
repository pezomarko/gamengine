//! The right side for how fast and how hard a blow is: the same panel as a movement's moments,
//! turned over. Whose skill it is stands over the numbers, and what it is in a fight under them,
//! where it is in sight whichever is pulled.

use super::chooser::{Asks, Chooser};
use super::desk::Desk;
use crate::id;
use crate::ui::{Canvas, Ink, Rect, Row, Style, Ui};

/// Lines of small words kept for the fight and for what is wrong with it: the numbers over them
/// do not move with the words.
const LINES: f32 = 6.0;

/// The width of the two that turn the panel over.
const SIDES: f32 = 116.0;

/// The panel's title, and at its right which of a blow's two sides is on it.
pub fn head<C: Canvas>(ui: &mut Ui<'_, C>, desk: &mut Desk, inner: &mut Rect, title: &str) {
    let s = ui.scale;
    let h = ui.button_height();
    // (No higher than the title alone: a moment's ten numbers have just the room on 1920 by 1080.)
    let row = inner.cut_top(ui.line_of(Style::Head) + 4.0 * s);
    if !desk.is_a_blow() {
        ui.text(Style::Head, Ink::Gold, row.x, row.y, title);
        return;
    }
    let mut title = title.to_string();
    while ui.measure(Style::Head, &title) > row.w - (SIDES + 4.0) * s && title.pop().is_some() {}
    ui.text(Style::Head, Ink::Gold, row.x, row.y, &title);
    let at = Rect::new(row.x + row.w - SIDES * s, row.y, SIDES * s, h);
    let first = if desk.poses() { "Keys" } else { "Moments" };
    let ways = [("moments", first), ("speed", "Speed")];
    let mut side = usize::from(desk.sets_speed());
    if ui.segmented(&id!("pose.side"), at, &ways, &mut side) {
        desk.show_speed(side == 1);
    }
}

/// The blow's whole length, in place of a title: whose it is stands under it.
pub fn whole(desk: &Desk) -> String {
    let act = desk.strikes().map(|m| m.act).unwrap_or_default();
    format!("{:.2} s in all", act.windup + act.active + act.recover)
}

/// Over the numbers: whose they are, who else has others, and the two presses that set the times at once.
pub fn over<C: Canvas>(ui: &mut Ui<'_, C>, desk: &mut Desk, inner: &mut Rect) {
    let s = ui.scale;
    let (whose, others) = desk.whose_speed();
    let row = inner.cut_top(ui.line_of(Style::Head));
    ui.text(Style::Head, Ink::Bone, row.x, row.y, &whose);
    let at = Rect::new(inner.x, inner.y, inner.w, 0.0);
    let used = ui.words(Style::Small, Ink::Dim, at, &others);
    inner.cut_top(used + 4.0 * s);
    if desk.speed_params().is_empty() {
        return;
    }
    let h = ui.button_height();
    let row = inner.cut_top(h + 6.0 * s);
    let cells = Row::new(Rect::new(row.x, row.y, row.w, h), 6.0 * s).split(2);
    let film = desk.filmed_times().is_some();
    let off = (!film).then_some("Open a filmed take first");
    if ui.button_or(id!("pose.skill.filmed"), cells[0], "As filmed", off) {
        desk.as_filmed();
    }
    let off = (!desk.is_set()).then_some("It is as in the game");
    if ui.button_or(id!("pose.skill.game"), cells[1], "As in the game", off) {
        desk.as_in_the_game();
    }
}

/// Under them: the fight, live; the damage that keeps it; and the list of every weapon's. The
/// list that is opened.
pub fn under<C: Canvas>(ui: &mut Ui<'_, C>, desk: &mut Desk, inner: &mut Rect) -> Option<Chooser> {
    let s = ui.scale;
    let (h, line) = (ui.button_height(), ui.line_of(Style::Small));
    let sets = !desk.speed_params().is_empty();
    let words = if sets { line * LINES + 2.0 * s } else { 0.0 };
    let buttons = if sets { 2.0 * h + 4.0 * s } else { h };
    let mut low = inner.cut_bottom(words + buttons + 6.0 * s);
    low.cut_top(6.0 * s);
    if sets {
        let mut fight = low.cut_top(words);
        let used = ui.words(Style::Small, Ink::Bone, fight, &desk.says_the_fight());
        fight.cut_top(used);
        if let Some(words) = desk.says_it_waits() {
            ui.words(Style::Small, Ink::Bad, fight, &words);
        }
        let at = low.cut_top(h + 4.0 * s);
        let at = Rect::new(at.x, at.y, at.w, h);
        if ui.button(id!("pose.skill.keep"), at, "Keep the damage a second") {
            desk.keep_the_second();
        }
    }
    let at = Rect::new(low.x, low.y, low.w, h);
    let opens = ui.button(id!("pose.skill.all"), at, "Every weapon's strike");
    opens.then(|| Chooser::new(Asks::Strikes, desk))
}

/// What is said under the last number.
pub fn told(desk: &Desk) -> String {
    let rough = "A rough estimate: one target, hit every time, struck again at once. Left out: \
                 elements, gear, crits, misses, stamina, bleeding.";
    let steps = "Times go in the server's steps, 1/64 s.";
    match (desk.speed_params().is_empty(), desk.stands_still()) {
        (true, _) => String::new(),
        (_, Some(stands)) => format!("{stands} {rough} {steps}"),
        _ => format!("{rough} {steps}"),
    }
}
