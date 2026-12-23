use super::*;

/// Hurt: the frame's edge goes red for a moment (LOOK.md 13).
pub(super) fn hud_hurt(hud: &mut Hud, hurt: f32, w: f32, h: f32) {
    if hurt <= 0.0 {
        return;
    }
    for (k, part) in [0.035_f32, 0.07, 0.11].into_iter().enumerate() {
        let (tx, ty) = (w * part, h * part);
        let red = [0.85, 0.05, 0.03, 0.22 * hurt / (k as f32 + 1.0)];
        hud.rect(0.0, 0.0, w, ty, red);
        hud.rect(0.0, h - ty, w, ty, red);
        hud.rect(0.0, ty, tx, h - 2.0 * ty, red);
        hud.rect(w - tx, ty, tx, h - 2.0 * ty, red);
    }
}

/// The names over the bodies, under everything else of the HUD: small print, a shade
/// behind it, the health under it where it is known.
pub(super) fn hud_tags(hud: &mut Hud, vp: glam::Mat4, tags: &[Tag], s: f32, cap: f32) {
    let print = (s * 0.5).max(1.0);
    for tag in tags {
        let Some((x, y)) = project(vp, hud.size, tag.at) else {
            continue;
        };
        let tw = hud.width(print, &tag.name);
        let (tx, ty) = ((x - tw * 0.5).round(), (y - (cap + 3.0) * print).round());
        hud.print(tx + 1.0, ty + 1.0, print, [0.0, 0.0, 0.0, 0.75], &tag.name);
        hud.print(tx, ty, print, tag.ink, &tag.name);
        if let Some(frac) = tag.health {
            let bw = (40.0 * print).max(tw * 0.8);
            hud.bar(
                (x - bw * 0.5).round(),
                y.round(),
                bw,
                3.0 * print,
                frac,
                tag.ink,
            );
        }
    }
}

/// The numbers (LOOK.md 13.8): in the title face over the head they belong to, what the
/// own hand dealt the largest, what others dealt and healed the smallest (13.13); each
/// floats up as it fades, with a shade behind. The own hurts in the first person have no
/// head in the frame: they fall from under the aim instead, where the eyes are.
pub(super) fn hud_pops(
    hud: &mut Hud,
    vp: glam::Mat4,
    pops: &[crate::fx::Pop],
    s: f32,
    first_person: bool,
) {
    use crate::fx::Blow;
    let (w, h) = hud.size;
    let face = if hud.has_face(hud::FaceId::Title) {
        hud::FaceId::Title
    } else {
        hud.words()
    };
    let (_, ascent) = hud.metrics(face);
    for pop in pops {
        let own = matches!(pop.blow, Blow::Taken | Blow::Healed);
        let (x, y) = if own && first_person {
            (w * 0.5, h * 0.5 + 100.0 * s - pop.lift * 40.0 * s)
        } else {
            let Some((x, y)) = project(vp, hud.size, pop.at) else {
                continue;
            };
            (x, y - pop.lift * 44.0 * s)
        };
        let print = match pop.blow {
            Blow::Dealt | Blow::Mended => s * 1.4,
            Blow::Taken | Blow::Healed => s,
            Blow::Blocked => (s * 0.6).max(1.0),
            Blow::Seen | Blow::SeenHealed => (s * 0.7).max(1.0),
        };
        let tw = hud.width_in(face, print, &pop.text);
        let (tx, ty) = ((x - tw * 0.5).round(), (y - ascent * print).round());
        let shade = [0.0, 0.0, 0.0, 0.8 * pop.ink[3]];
        hud.text_in(face, tx + 1.0, ty + 1.0, print, shade, &pop.text);
        hud.text_in(face, tx, ty, print, pop.ink, &pop.text);
    }
}

/// The aim: a dot in the middle. The combo counter (MODES.md 4.6), right of the aim:
/// two hits or more within two seconds of each other, fading over the two seconds
/// after the last.
pub(super) fn hud_aim(hud: &mut Hud, w: f32, h: f32, s: f32, combo: (u32, f32)) {
    hud.rect(w * 0.5 - 2.0, h * 0.5 - 2.0, 4.0, 4.0, hud::SHADE);
    hud.rect(w * 0.5 - 1.0, h * 0.5 - 1.0, 2.0, 2.0, hud::WHITE);
    if combo.0 >= 2 && combo.1 < COMBO_SECS {
        let fade = 1.0 - combo.1 / COMBO_SECS;
        let text = format!("{} hits", combo.0);
        let print = s * 1.2;
        let ink = [1.0, 0.85, 0.3, fade];
        hud.text(
            w * 0.5 + 18.0 * s + 1.0,
            h * 0.5 - 8.0 * s + 1.0,
            print,
            [0.0, 0.0, 0.0, 0.8 * fade],
            &text,
        );
        hud.text(w * 0.5 + 18.0 * s, h * 0.5 - 8.0 * s, print, ink, &text);
    }
}

/// The gun mode (MODES.md 3.8): the crosshair opens with the cone, four lines whose gap
/// is the cone's angle on the screen; the magazine over the reserve bottom right, in
/// red below half a magazine, "reloading" while the hands are at it; the scope's mask
/// and its lines.
#[allow(clippy::too_many_arguments)]
pub(super) fn hud_gun(
    hud: &mut Hud,
    c: &ClientState,
    s: f32,
    cap: f32,
    line: f32,
    crouched: bool,
    scoped: bool,
    zoom: f32,
) {
    let Some((f, g)) = c.mover.gun_in_hand(&c.sheet.kit) else {
        return;
    };
    let (w, h) = hud.size;
    let now = c.tick;
    let cone = gm_core::sim::cone_deg(
        f,
        c.sheet.derived.max_speed,
        &c.mover,
        g,
        crouched,
        scoped,
        g.spray,
        now,
    );
    let per_deg = h / (crate::render::fov_y_deg() / zoom.max(1.0));
    let gap = (cone * per_deg).max(4.0 * s);
    let len = 6.0 * s;
    let (cx, cy) = (w * 0.5, h * 0.5);
    for (dx, dy, lw, lh) in [
        (-gap - len, -s * 0.5, len, s),
        (gap, -s * 0.5, len, s),
        (-s * 0.5, -gap - len, s, len),
        (-s * 0.5, gap, s, len),
    ] {
        hud.rect(cx + dx - 1.0, cy + dy - 1.0, lw + 2.0, lh + 2.0, hud::SHADE);
        hud.rect(cx + dx, cy + dy, lw, lh, hud::WHITE);
    }
    if zoom > 1.0 {
        let r = h * 0.42;
        let mask = [0.0, 0.0, 0.0, 0.92];
        hud.rect(0.0, 0.0, w, cy - r, mask);
        hud.rect(0.0, cy + r, w, h - cy - r, mask);
        hud.rect(0.0, cy - r, cx - r, 2.0 * r, mask);
        hud.rect(cx + r, cy - r, w - cx - r, 2.0 * r, mask);
        hud.rect(cx - r, cy - s * 0.5, 2.0 * r, s, [0.0, 0.0, 0.0, 0.6]);
        hud.rect(cx - s * 0.5, cy - r, s, 2.0 * r, [0.0, 0.0, 0.0, 0.6]);
    }
    let low = (g.magazine as u32) * 2 < f.magazine as u32 || g.magazine == 0;
    let ink = if low { hud::RED } else { hud::WHITE };
    let text = format!("{} / {}", g.magazine, g.reserve);
    let print = s * 2.0;
    let tw = hud.width(print, &text);
    // (Above the corner's "Esc menu" line.)
    let (x, y) = (w - 16.0 - tw, h - 16.0 - line - cap * print);
    hud.print(x + 1.0, y + 1.0, print, hud::SHADE, &text);
    hud.print(x, y, print, ink, &text);
    if c.mover.reloading(now) {
        let word = "reloading";
        let tw = hud.width(s, word);
        hud.label(w - 16.0 - tw, y - line, s, hud::YELLOW, word);
    }
}
