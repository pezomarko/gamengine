use super::*;

/// A finger's controls (MODES.md 5.6): the stick where the finger landed, and the
/// buttons in the corners, lit while held. The hotbar's cells are their own buttons.
pub(super) fn hud_touch(hud: &mut Hud, touch: &TouchHud<'_>, s: f32, cap: f32) {
    if let Some((centre, knob)) = touch.stick {
        let reach = touch::STICK_DOTS * s;
        let c = Vec2::new(centre.0, centre.1);
        hud.wedge(c, reach, 0.0, 1.0, [1.0, 1.0, 1.0, 0.12]);
        let len = (knob.0 * knob.0 + knob.1 * knob.1).sqrt();
        let k = if len > reach {
            Vec2::new(knob.0 / len * reach, knob.1 / len * reach)
        } else {
            Vec2::new(knob.0, knob.1)
        };
        hud.wedge(c + k, reach * 0.4, 0.0, 1.0, [1.0, 1.0, 1.0, 0.35]);
    }
    for (button, r) in touch.buttons {
        let word = match button {
            TouchButton::Menu => "menu",
            TouchButton::Jump => "jump",
            TouchButton::Sit => "sit",
            TouchButton::Secondary => "2",
            TouchButton::Use => "E",
            TouchButton::Hot(_) => continue,
        };
        let held = touch.held.contains(button);
        let fill = if held {
            [1.0, 0.85, 0.3, 0.55]
        } else {
            [0.0, 0.0, 0.0, 0.35]
        };
        if !hud.frame(r.x, r.y, r.w, r.h, "hotbar_cell", s, hud::PLAIN) {
            hud.rect(r.x, r.y, r.w, r.h, [0.1, 0.1, 0.12, 0.6]);
        }
        hud.rect(
            r.x + 2.0 * s,
            r.y + 2.0 * s,
            r.w - 4.0 * s,
            r.h - 4.0 * s,
            fill,
        );
        let tw = hud.width(s, word);
        hud.print(
            r.x + (r.w - tw) * 0.5,
            r.y + (r.h - cap * s) * 0.5,
            s,
            hud::WHITE,
            word,
        );
    }
}
