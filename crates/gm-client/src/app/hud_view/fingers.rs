use super::*;
use gm_words::{W, w};

/// A finger's controls (MODES.md 5.6): the stick where the finger landed, and round
/// buttons in the corners, each with its word, lit while held. The bar's cells are their
/// own buttons.
pub(super) fn hud_touch<C: HudCanvas>(ui: &mut Ui<'_, C>, touch: &TouchHud<'_>, facts: &HudFacts) {
    let s = ui.scale;
    if let Some((centre, knob)) = touch.stick {
        let reach = touch::STICK_DOTS * s;
        let c = Vec2::new(centre.0, centre.1);
        ui.canvas.wedge(c, reach, 0.0, 1.0, [1.0, 1.0, 1.0, 0.12]);
        let len = (knob.0 * knob.0 + knob.1 * knob.1).sqrt();
        let k = if len > reach {
            Vec2::new(knob.0 / len * reach, knob.1 / len * reach)
        } else {
            Vec2::new(knob.0, knob.1)
        };
        ui.canvas
            .wedge(c + k, reach * 0.4, 0.0, 1.0, [1.0, 1.0, 1.0, 0.35]);
    }
    for (button, r) in touch.buttons {
        // What it does, in a word of the table; the second move by its own name.
        let second = facts
            .cells
            .iter()
            // (The gun style's button is the scope.)
            .filter(|_| facts.style != gm_core::vocab::Mode::Fps)
            .find(|c| c.kind == "second" && !c.locked())
            .map(|c| c.name.as_str());
        let word = match button {
            TouchButton::Hot(_) => continue,
            TouchButton::Menu => w(W::UiHudTouchMenu),
            TouchButton::Sit => w(W::UiHudTouchSit),
            TouchButton::Jump => w(W::UiHudTouchJump),
            TouchButton::Secondary if second.is_some() => second.unwrap_or(""),
            other => keys::cap_of(keys::Input::Button(*other)),
        };
        let held = touch.held.contains(button);
        let centre = Vec2::new(r.x + r.w * 0.5, r.y + r.h * 0.5);
        let radius = r.w.min(r.h) * 0.5;
        // A round plate in a bronze line; gold while a finger holds it. (A square under
        // it for a canvas that draws no disc: a test's.)
        let rim = if held { ui::FOCUS } else { ui::palette::BRONZE };
        if !ui.canvas.wedge(centre, radius, 0.0, 1.0, rim) {
            ui.canvas.rect(r.x, r.y, r.w, r.h, ui::PLATE);
        }
        ui.canvas.wedge(centre, radius - s, 0.0, 1.0, ui::PLATE);
        ui.set_ground(ui::Ground::Wood);
        let style = if ui.measure(Style::Text, word) <= r.w - 6.0 * s {
            Style::Text
        } else {
            Style::Small
        };
        let tw = ui.measure(style, word);
        text_mid(
            ui,
            style,
            if held { Ink::Gold } else { Ink::Bone },
            (r.x + (r.w - tw) * 0.5).round(),
            (r.y, r.h),
            word,
        );
    }
}
