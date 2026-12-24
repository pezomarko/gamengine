use super::*;
use gm_words::{W, w};

/// What a finger's button is called on the record (`hud.touch.menu`): a script taps it by
/// this, and a layout's test holds it apart from the rest.
fn touch_key(button: TouchButton) -> &'static str {
    match button {
        TouchButton::Menu => "menu",
        TouchButton::Sit => "sit",
        TouchButton::Jump => "jump",
        TouchButton::Secondary => "second",
        TouchButton::Use => "use",
        TouchButton::Hot(_) => "cell",
        TouchButton::Journey => "journey",
    }
}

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
            .find(|c| c.kind == "second");
        // A second move not earned yet is named as its cell is, and dim.
        let locked = *button == TouchButton::Secondary && second.is_some_and(|c| c.locked());
        let second = second.map(|c| c.name.as_str());
        let word = match button {
            // (The bar's cells and the tracker's paper are drawn as themselves.)
            TouchButton::Hot(_) | TouchButton::Journey => continue,
            TouchButton::Menu => w(W::UiHudTouchMenu),
            TouchButton::Sit => w(W::UiHudTouchSit),
            TouchButton::Jump => w(W::UiHudTouchJump),
            TouchButton::Use => w(W::UiHudTouchUse),
            TouchButton::Secondary => second.unwrap_or(w(W::UiHudTouchSights)),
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
        ui.saw(ui::Seen {
            // (As a cell of the bar is: its word is not held to the disc's width.)
            kind: ui::SeenKind::Cell,
            id: Some(Id::of("hud.touch", touch_key(*button))),
            text: word.to_string(),
            rect: *r,
            off: locked,
            ..ui::Seen::default()
        });
        // The words in the text face where they fit the plate on one line, else in
        // small print, a word a line where two are too wide together.
        let room = r.w - 8.0 * s;
        let style = if ui.measure(Style::Text, word) <= room {
            Style::Text
        } else {
            Style::Small
        };
        let lines = ui::wrap_measured(word, room, |t| ui.measure(style, t));
        let line = ui.line_of(style);
        let ink = if held {
            Ink::Gold
        } else if locked {
            Ink::Dim
        } else {
            Ink::Bone
        };
        let top = r.y + (r.h - line * lines.len() as f32) * 0.5;
        for (i, l) in lines.iter().enumerate() {
            let tw = ui.measure(style, l);
            text_mid(
                ui,
                style,
                ink,
                (r.x + (r.w - tw) * 0.5).round(),
                (top + i as f32 * line, line),
                l,
            );
        }
    }
}
