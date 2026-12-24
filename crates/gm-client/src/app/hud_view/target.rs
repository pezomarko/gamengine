use super::*;

/// The creature being fought, top middle; messages under it.
pub(super) fn hud_target_and_messages(
    hud: &mut Hud,
    o: &Online,
    target: Option<&(String, u16, u16)>,
    s: f32,
    line: f32,
    w: f32,
) {
    let mut y = 16.0;
    // A line stands in the middle, or right of the own plate where the middle would lie
    // under it (a narrow frame: 640 dots at 1280 x 720).
    let left = if hud.skinned {
        16.0 + (OWN_PLATE_DOTS + 8.0) * s
    } else {
        20.0
    };
    let room = w - left - 20.0;
    let mid = |tw: f32| ((w - tw) * 0.5).max(left).round();
    if let Some(next) = next_step(o) {
        let shown = fit(hud, s, &next, room);
        let tw = hud.width(s, &shown);
        hud.label(mid(tw), y, s, hud::DIM, &shown);
        y += line;
    }
    if let Some((name, health, max)) = target {
        let tw = hud.width(s, name);
        hud.label(mid(tw), y, s, hud::WHITE, name);
        y += line;
        let bw = (w * 0.34).min(520.0);
        // The bar, and its numbers after it on a plate of their own: never on the fill.
        let count = format!("{health} / {max}");
        let small = hud.small();
        let (_, small_cap) = hud.metrics(small);
        let cw = hud.width_in(small, s, &count) + 8.0 * s;
        let x = mid(bw + cw);
        hud.frame(x, y, bw, 9.0 * s, "bar_track", s, hud::PLAIN);
        let fill =
            ((bw - 2.0 * s) * (*health as f32 / (*max).max(1) as f32).clamp(0.0, 1.0)).round();
        if fill > 0.0 {
            hud.image(x + s, y + s, fill, 7.0 * s, "bar_fill", ui::HEALTH);
            hud.rect(x + s, y + s, fill, 2.0 * s, ui::SHINE);
        }
        hud.rect(x + bw, y - s, cw, 11.0 * s, hud::SHADE);
        hud.text_in(
            small,
            x + bw + 4.0 * s,
            y + ((9.0 - small_cap) * 0.5).round() * s,
            s,
            hud::WHITE,
            &count,
        );
        y += 9.0 * s + 10.0;
    }
    for (at, text, colour) in &o.messages {
        if at.elapsed().as_secs_f32() > MESSAGE_SECS {
            continue;
        }
        // A long line is cut to the screen: the log has the whole of it.
        let shown = fit(hud, s, text, room);
        let tw = hud.width(s, &shown);
        hud.label(mid(tw), y, s, *colour, &shown);
        y += line;
    }
}
