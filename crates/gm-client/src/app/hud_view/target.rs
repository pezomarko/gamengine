use super::*;
use gm_words::{W, w};

/// The zone's lines, until `notice.rs` has its lanes (UI-05 replaces this file's
/// drawing): one under the other on plates, top middle, under the plate of the one
/// fought; and the line that says how a squad is commanded, while it is.
pub(super) fn hud_messages<C: HudCanvas>(ui: &mut Ui<'_, C>, facts: &HudFacts, layout: &HudLayout) {
    let s = ui.scale;
    let (fw, _) = layout.size;
    let h = 14.0 * s;
    // Between the own plate and the tracker, under where the one fought stands.
    let (left, right) = (
        layout.own.x + layout.own.w + 8.0 * s,
        layout.tracker.x - 8.0 * s,
    );
    let room = (right - left).max(60.0 * s);
    let mut y = layout.target.y + 60.0 * s;
    let command = facts
        .commanding
        .then(|| (w(W::UiHudCommand).to_string(), Ink::Gold));
    for (text, ink) in command.iter().chain(&facts.messages) {
        // A long line goes on under itself: the log has it too.
        for line in ui::wrap_measured(text, room - 10.0 * s, |t| ui.measure(Style::Small, t)) {
            let tw = ui.measure(Style::Small, &line);
            let x = (((fw - tw) * 0.5).max(left + 5.0 * s)).round();
            let plate = Rect::new(x - 5.0 * s, y, tw + 10.0 * s, h);
            ui.plate(plate);
            text_mid(ui, Style::Small, *ink, x, (plate.y, plate.h), &line);
            y += h + s;
        }
    }
}
