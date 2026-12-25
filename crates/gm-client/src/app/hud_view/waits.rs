use super::*;
use crate::rpg::Act;
use gm_core::vocab::{Ability, Origin, Status, Trigger, Verb};
use gm_words::{W, say};

/// A cast of the Classic style that waits for a click to say where (MODES.md 5.3): its
/// picture, what to click, and where the pointer is.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct WaitFacts {
    pub icon: Option<String>,
    pub kind: &'static str,
    pub line: String,
    /// `None` under a finger.
    pub pointer: Option<(f32, f32)>,
}

impl WaitFacts {
    pub(super) fn of(
        c: &ClientState,
        cells: &[HotbarCell],
        act: Act,
        pointer: Option<(f32, f32)>,
    ) -> Option<WaitFacts> {
        let action = match act {
            Act::Primary => keys::Action::Attack,
            Act::Secondary => keys::Action::Second,
            Act::Active(n) => keys::Action::Skill(n),
        };
        let cell = cells.iter().find(|cell| cell.action == action)?;
        let slot = crate::rpg::Rpg::slot_of(&c.sheet.kit, act)?;
        let row = asks(&c.sheet.kit.abilities[slot as usize], pointer.is_none());
        Some(WaitFacts {
            icon: cell.icon.clone(),
            kind: cell.kind,
            line: say(row, &[("ability", cell.name.as_str().into())]),
            pointer,
        })
    }
}

/// What a waiting cast asks for: whom to heal, an enemy, somebody, or a place.
fn asks(ab: &Ability, finger: bool) -> W {
    let aimed = |s: &gm_core::vocab::Step| matches!(&s.verb, Verb::AreaEffect(area) if matches!(area.origin, Origin::Aim { .. }));
    let mends = |s: &gm_core::vocab::Step| {
        let regen = |t: &Trigger| matches!(t, Trigger::Status(s) if s.status == Status::Regen);
        matches!(&s.verb, Verb::Projectile(p) if p.on_hit.iter().any(regen))
    };
    let harms = crate::rpg::harms(ab);
    let (mouse, touch) = if ab.steps.iter().any(aimed) {
        (W::UiHudCastPlace, W::UiHudCastPlaceTouch)
    } else if harms {
        (W::UiHudCastEnemy, W::UiHudCastEnemyTouch)
    } else if ab.steps.iter().any(mends) {
        (W::UiHudCastHeal, W::UiHudCastHealTouch)
    } else if ab.shoots() {
        (W::UiHudCastWhom, W::UiHudCastWhomTouch)
    } else {
        (W::UiHudCastPlace, W::UiHudCastPlaceTouch)
    };
    if finger { touch } else { mouse }
}

/// The line over the bar while a cast waits, and the cast's picture at the pointer: the
/// system's own pointer is a thin cross that nobody finds in a dark room (PLAY-B, B-42).
pub(super) fn hud_waits<C: HudCanvas>(ui: &mut Ui<'_, C>, f: &WaitFacts, layout: &mut HudPlaces) {
    let s = ui.scale;
    let style = Style::Text;
    // In the statuses' row, before them: the lesson over it stays where it is.
    let h = 22.0 * s;
    let (x, y) = layout.statuses;
    let words = ui.measure(style, &f.line);
    let plate = Rect::new(x.round(), y.round(), words + h + 8.0 * s, h);
    ui.plate(plate);
    let side = 16.0 * s;
    let icon = |ui: &mut Ui<'_, C>, x: f32, y: f32| {
        let at = Rect::new(x.round(), y.round(), side, side);
        ui.icon(at, f.icon.as_deref(), f.kind, ui::IconState::Ready);
    };
    icon(ui, plate.x + 3.0 * s, plate.y + 3.0 * s);
    let at = plate.x + h + 2.0 * s;
    text_mid(ui, style, Ink::Gold, at, (plate.y, plate.h), &f.line);
    saw(ui, Id::lit("hud.cast"), &f.line, plate);
    layout.statuses.0 += plate.w + 6.0 * s;
    let (fw, fh) = ui.size();
    let Some((px, py)) = f.pointer else { return };
    let r = h.round();
    let (px, py) = (px + 9.0 * s, py + 9.0 * s);
    if px < 0.0 || py < 0.0 || px + r > fw || py + r > fh {
        return;
    }
    let at = Rect::new(px.round(), py.round(), r, r);
    let rim = ui::FOCUS;
    ui.canvas
        .rect(at.x - s, at.y - s, at.w + 2.0 * s, at.h + 2.0 * s, rim);
    ui.canvas.rect(at.x, at.y, at.w, at.h, ui::WELL);
    icon(ui, at.x + 3.0 * s, at.y + 3.0 * s);
}
