//! The First Person style's sight (MODES.md 3.8): the dot a shot goes to, four arms that
//! stand as far from it as the shot may stray, and under it, for what drops on its way, a
//! mark for where it is at twenty metres and at thirty.

use super::*;
use gm_core::movement::MoveVars;

/// How far off the marks of a drop are for, in the engine's units: 20 m and 30 m.
const MARKS: [f32; 2] = [640.0, 960.0];

/// The weapon in hand, as the sight shows it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct SightFacts {
    /// How far off the look a shot may go, in degrees; `None` for a hand that shoots nothing
    /// (the knife): the dot alone.
    pub cone: Option<f32>,
    /// How far under the look the shot is at each of `MARKS`: the share of the way it has
    /// fallen.
    pub falls: [f32; 2],
    /// The degrees the frame is high, unzoomed.
    pub fov: f32,
}

impl SightFacts {
    /// Of the own body in the First Person style; `gun` is the firearm in hand (its cone
    /// opens and closes, MODES.md 3.4).
    pub(super) fn of(c: &ClientState, gun: Option<&GunFacts>) -> Option<SightFacts> {
        let kit = &c.sheet.kit;
        if kit.mode != gm_core::vocab::Mode::Fps {
            return None;
        }
        let bolt = c
            .mover
            .in_hand(kit)
            .and_then(|i| kit.abilities.get(i as usize))
            .and_then(|a| {
                a.steps.iter().find_map(|s| match &s.verb {
                    gm_core::vocab::Verb::Projectile(p) => Some(p),
                    _ => None,
                })
            });
        Some(SightFacts {
            cone: bolt.map(|p| p.spread_deg + gun.map_or(0.0, |g| g.cone)),
            falls: bolt.map_or([0.0; 2], |p| {
                MARKS.map(|far| {
                    let pull = MoveVars::QUAKE.gravity * p.gravity_scale;
                    0.5 * pull * far / (p.speed * p.speed).max(1.0)
                })
            }),
            fov: crate::render::fov_y_deg(),
        })
    }
}

/// The pieces of the sight at a scale: the dot, the arms with `gap` pixels between the dot's
/// middle and each, the marks at `falls` pixels under it. Each is bone on a dark edge, so that
/// it is seen on the sky and in a cellar alike.
fn pieces(s: f32, (cx, cy): (f32, f32), gap: Option<f32>, falls: [f32; 2]) -> Vec<Rect> {
    let thick = s.round().max(1.0);
    let mid = |v: f32| (v - thick * 0.5).round();
    let dot = (1.5 * s).round().max(2.0);
    let middle = |v: f32| (v - dot * 0.5).round();
    let mut out = vec![Rect::new(middle(cx), middle(cy), dot, dot)];
    let Some(gap) = gap else { return out };
    let (gap, long) = (gap.max(4.0 * s).round(), 5.0 * s);
    let (x, y) = (cx.round(), cy.round());
    out.extend([
        Rect::new(x - gap - long, mid(cy), long, thick),
        Rect::new(x + gap, mid(cy), long, thick),
        Rect::new(mid(cx), y - gap - long, thick, long),
        Rect::new(mid(cx), y + gap, thick, long),
    ]);
    // (Clear of the arm under the dot: a shot that hardly drops has no marks.)
    let clear = gap + long + 2.0 * s;
    for (fall, wide) in falls.into_iter().zip([7.0 * s, 4.0 * s]) {
        if fall >= clear {
            out.push(Rect::new(
                (cx - wide * 0.5).round(),
                mid(cy + fall),
                wide,
                thick,
            ));
        }
    }
    out
}

/// The sight in the middle of the frame; `zoom` is the frame's (a scope's, or the closer look
/// of a weapon without one).
pub(super) fn hud_sight<C: HudCanvas>(ui: &mut Ui<'_, C>, sight: &SightFacts, zoom: f32) {
    let s = ui.scale;
    let (w, h) = ui.size();
    let half = (sight.fov / zoom.max(1.0) * 0.5).to_radians();
    // Pixels from the middle of the frame to what is one unit off the look for each unit of
    // the way.
    let far = h * 0.5 / half.tan();
    let gap = sight.cone.map(|cone| cone.to_radians().tan() * far);
    let pieces = pieces(s, (w * 0.5, h * 0.5), gap, sight.falls.map(|f| f * far));
    let edge = (s * 0.75).round().max(1.0);
    for r in &pieces {
        ui.canvas.rect(
            r.x - edge,
            r.y - edge,
            r.w + 2.0 * edge,
            r.h + 2.0 * edge,
            ui::PLATE,
        );
    }
    for r in &pieces {
        ui.canvas.rect(r.x, r.y, r.w, r.h, ui::TEXT);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The bow of the content (1,600 units a second, 0.4 of gravity, a spread of 0.3 degrees).
    fn bow() -> SightFacts {
        let fall = |far: f32| 0.5 * 800.0 * 0.4 * far / (1600.0 * 1600.0);
        SightFacts {
            cone: Some(0.3),
            falls: MARKS.map(fall),
            fov: 75.0,
        }
    }

    fn sight(size: (f32, f32), s: f32, facts: &SightFacts) -> Vec<Rect> {
        let far = size.1 * 0.5 / (facts.fov * 0.5).to_radians().tan();
        let gap = facts.cone.map(|c| c.to_radians().tan() * far);
        let middle = (size.0 * 0.5, size.1 * 0.5);
        pieces(s, middle, gap, facts.falls.map(|f| f * far))
    }

    #[test]
    fn the_sight_is_round_the_middle_and_small_at_every_size() {
        for (size, s) in [
            ((1280.0, 720.0), 1.0),
            ((1280.0, 720.0), 2.0),
            ((1920.0, 1080.0), 2.0),
            ((2560.0, 1440.0), 3.0),
        ] {
            let parts = sight(size, s, &bow());
            let (cx, cy) = (size.0 * 0.5, size.1 * 0.5);
            let dot = parts[0];
            assert!((dot.x + dot.w * 0.5 - cx).abs() <= 0.5, "{dot:?}");
            assert!((dot.y + dot.h * 0.5 - cy).abs() <= 0.5, "{dot:?}");
            assert!(dot.w >= 2.0 && dot.w <= size.1 / 200.0, "{dot:?}");
            for arm in &parts[1..5] {
                let reach = [arm.x, arm.x + arm.w].map(|x| (x - cx).abs());
                let up = [arm.y, arm.y + arm.h].map(|y| (y - cy).abs());
                let most = reach.into_iter().chain(up).fold(0.0, f32::max);
                assert!(most <= size.1 * 0.03, "{size:?} {arm:?}");
            }
        }
    }

    #[test]
    fn the_marks_under_the_dot_are_where_a_bow_s_arrow_is() {
        // An eye looking along x; the arrow 20 and 30 metres off, fallen by half of g t squared.
        let size = (1920.0, 1080.0);
        let parts = sight(size, 2.0, &bow());
        assert_eq!(parts.len(), 7, "the dot, four arms, two marks");
        let vp = crate::render::view_proj_zoomed(Vec3::ZERO, 0.0, 0.0, size.0 / size.1, 1.0);
        for (far, mark) in MARKS.into_iter().zip(&parts[5..]) {
            let t = far / 1600.0;
            let clip = vp * Vec3::new(far, 0.0, -0.5 * 320.0 * t * t).extend(1.0);
            let y = (1.0 - clip.y / clip.w) * 0.5 * size.1;
            assert!((mark.y + mark.h * 0.5 - y).abs() <= 1.0, "{mark:?} for {y}");
        }
        // A musket's ball does not drop, and a knife is a dot.
        let musket = SightFacts {
            falls: [2.0e-5; 2],
            ..bow()
        };
        assert_eq!(sight(size, 2.0, &musket).len(), 5);
        let knife = SightFacts {
            cone: None,
            ..musket
        };
        assert_eq!(sight(size, 2.0, &knife).len(), 1);
    }
}
