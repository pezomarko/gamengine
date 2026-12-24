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

/// The names over the bodies, under everything else of the HUD: small print on a tag
/// of its own (nothing is read off the world behind it), the health under it where it
/// is known.
pub(super) fn hud_tags(hud: &mut Hud, vp: glam::Mat4, tags: &[Tag], s: f32) {
    let face = hud.small();
    let (_, cap) = hud.metrics(face);
    for tag in tags {
        let Some((x, y)) = project(vp, hud.size, tag.at) else {
            continue;
        };
        let tw = hud.width_in(face, s, &tag.name);
        let (tx, ty) = ((x - tw * 0.5).round(), (y - (cap + 5.0) * s).round());
        let plate = (tx - 4.0 * s, ty - 3.0 * s, tw + 8.0 * s, (cap + 6.0) * s);
        if !hud.frame(plate.0, plate.1, plate.2, plate.3, "tag", s, hud::PLAIN) {
            hud.rect(plate.0, plate.1, plate.2, plate.3, hud::SHADE);
        }
        hud.text_in(face, tx, ty, s, tag.ink, &tag.name);
        if let Some(frac) = tag.health {
            let bw = (40.0 * s).max(tw + 8.0 * s);
            hud.bar(
                (x - bw * 0.5).round(),
                (y + 2.0 * s).round(),
                bw,
                2.0 * s,
                frac,
                tag.ink,
            );
        }
    }
}

/// The numbers (LOOK.md 13.8): over the head they belong to, what the own hand dealt in
/// the big face, what it took in the head face, what others dealt and healed and a
/// block in the text face (13.13), each at the whole scale: a texel is a pixel; each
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
    let has = hud.has_face(hud::FaceId::Big);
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
        let face = match pop.blow {
            _ if !has => hud.words(),
            Blow::Dealt | Blow::Mended => hud::FaceId::Big,
            Blow::Taken | Blow::Healed => hud::FaceId::Head,
            Blow::Blocked | Blow::Seen | Blow::SeenHealed => hud::FaceId::Text,
        };
        let (_, ascent) = hud.metrics(face);
        let tw = hud.width_in(face, s, &pop.text);
        let (tx, ty) = ((x - tw * 0.5).round(), (y - ascent * s).round());
        // A dark line round it, as far as a dot: read over a bright wall and a dark one.
        let shade = [0.011, 0.007, 0.005, 0.9 * pop.ink[3]];
        for (dx, dy) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0), (0.0, 2.0)] {
            hud.text_in(face, tx + dx * s, ty + dy * s, s, shade, &pop.text);
        }
        hud.text_in(face, tx, ty, s, pop.ink, &pop.text);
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
pub(super) fn hud_gun(
    hud: &mut Hud,
    c: &ClientState,
    s: f32,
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
    // In the big face on a plate of its own, above the corner's "Esc menu" line.
    let face = if hud.has_face(hud::FaceId::Big) {
        hud::FaceId::Big
    } else {
        hud.words()
    };
    let (_, big_cap) = hud.metrics(face);
    let tw = hud.width_in(face, s, &text);
    let (x, y) = (
        w - 16.0 - 6.0 * s - tw,
        h - 16.0 - line - (big_cap + 5.0) * s,
    );
    hud.frame(
        x - 6.0 * s,
        y - 5.0 * s,
        tw + 12.0 * s,
        (big_cap + 10.0) * s,
        "plate",
        s,
        hud::PLAIN,
    );
    hud.text_in(face, x, y, s, ink, &text);
    if c.mover.reloading(now) {
        let word = "reloading";
        let tw = hud.width(s, word);
        hud.label(w - 16.0 - tw, y - line, s, hud::YELLOW, word);
    }
}
