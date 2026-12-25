//! The sight of the two styles that aim with the middle of the frame, First Person and Action
//! (MODES.md 15.3): the dot a shot goes to, four arms that stand as far from it as the shot
//! may stray, and in First Person, under it, for what drops on its way, a mark for where it is
//! at twenty metres and at thirty. The Classic style aims with the pointer and has none.

use super::*;
use gm_core::movement::MoveVars;

/// How near to the sight the way's mark gives way, in dots.
const ASIDE: f32 = 18.0;

/// Whether the sight is on `mark` or beside it: what is under it is what one looks at.
pub(super) fn sight_on(size: (f32, f32), s: f32, mark: Rect) -> bool {
    mark.inset(-ASIDE * s)
        .contains((size.0 * 0.5, size.1 * 0.5))
}

/// How far off the marks of a drop are for, in the engine's units: 20 m and 30 m.
const MARKS: [f32; 2] = [640.0, 960.0];

/// The weapon in hand, as the sight shows it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct SightFacts {
    /// How far off the look a shot may go, in degrees; 0 for a hand that shoots nothing.
    pub cone: f32,
    /// How far under the look the shot is at each of `MARKS`: the share of the way it has
    /// fallen.
    pub falls: [f32; 2],
    /// The degrees the frame is high, unzoomed.
    pub fov: f32,
    /// The body under the sight is out of the weapon's reach.
    pub falls_short: bool,
}

impl SightFacts {
    /// Of the own body in a style that aims with the middle of the frame; `gun` is the firearm
    /// in hand (its cone opens and closes, MODES.md 3.4).
    pub(super) fn of(
        c: &ClientState,
        gun: Option<&GunFacts>,
        falls_short: bool,
    ) -> Option<SightFacts> {
        use gm_core::vocab::Mode;
        let style = c.sheet.kit.mode;
        if style == Mode::Rpg {
            return None;
        }
        let bolt = first_person::sight_bolt(c);
        // (Seen over the shoulder a drop is no one place under the middle of the frame.)
        let drops = bolt.filter(|_| style == Mode::Fps);
        Some(SightFacts {
            cone: bolt.map_or(0.0, |p| p.spread_deg) + gun.map_or(0.0, |g| g.cone),
            falls: drops.map_or([0.0; 2], |p| {
                MARKS.map(|far| {
                    let pull = MoveVars::QUAKE.gravity * p.gravity_scale;
                    0.5 * pull * far / (p.speed * p.speed).max(1.0)
                })
            }),
            fov: crate::render::fov_y_deg(),
            falls_short,
        })
    }
}

/// The pieces of the sight at the interface's scale `s` (a finger's glass has the larger):
/// the dot, the arms with `gap` pixels between the dot's middle and each, the marks at `falls`
/// pixels under it.
fn pieces(s: f32, (cx, cy): (f32, f32), gap: f32, falls: [f32; 2]) -> Vec<Rect> {
    let thick = s.round().max(1.0);
    let mid = |v: f32| (v - thick * 0.5).round();
    let dot = (1.5 * s).round().max(2.0);
    let middle = |v: f32| (v - dot * 0.5).round();
    let mut out = vec![Rect::new(middle(cx), middle(cy), dot, dot)];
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

/// The sight on a body the weapon does not reach: open in the middle, the arms' outer ends
/// alone (its marks as they are). Another shape and not only another ink.
fn short_of_it(s: f32, whole: Vec<Rect>) -> Vec<Rect> {
    let half = |v: f32| (v * 0.5).round();
    let marks = whole.iter().skip(5).copied();
    let ends = whole.iter().skip(1).take(4).enumerate().map(|(i, r)| {
        let out = 2.0 * s;
        match i {
            0 => Rect::new(r.x - out, r.y, half(r.w), r.h),
            1 => Rect::new(r.x + r.w + out - half(r.w), r.y, half(r.w), r.h),
            2 => Rect::new(r.x, r.y - out, r.w, half(r.h)),
            _ => Rect::new(r.x, r.y + r.h + out - half(r.h), r.w, half(r.h)),
        }
    });
    ends.chain(marks).collect()
}

/// The sight in the middle of the frame, bone on a dark edge, so that it is seen on the sky and
/// in a cellar alike; `zoom` is the frame's (a scope's, or the closer look of a weapon without
/// one).
pub(super) fn hud_sight<C: HudCanvas>(ui: &mut Ui<'_, C>, sight: &SightFacts, zoom: f32) {
    let s = ui.scale;
    let (w, h) = ui.size();
    let half = (sight.fov / zoom.max(1.0) * 0.5).to_radians();
    // Pixels from the middle of the frame to what is one unit off the look for each unit of
    // the way.
    let far = h * 0.5 / half.tan();
    let gap = sight.cone.to_radians().tan() * far;
    let mut pieces = pieces(s, (w * 0.5, h * 0.5), gap, sight.falls.map(|f| f * far));
    let ink = if sight.falls_short {
        pieces = short_of_it(s, pieces);
        ui::OFF
    } else {
        ui::TEXT
    };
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
        ui.canvas.rect(r.x, r.y, r.w, r.h, ink);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The bow of the content (1,600 units a second, 0.4 of gravity, a spread of 0.3 degrees).
    fn bow() -> SightFacts {
        let fall = |far: f32| 0.5 * 800.0 * 0.4 * far / (1600.0 * 1600.0);
        SightFacts {
            cone: 0.3,
            falls: MARKS.map(fall),
            fov: 75.0,
            falls_short: false,
        }
    }

    fn sight(size: (f32, f32), s: f32, facts: &SightFacts) -> Vec<Rect> {
        let far = size.1 * 0.5 / (facts.fov * 0.5).to_radians().tan();
        let gap = facts.cone.to_radians().tan() * far;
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
            // A phone on its side, three of the glass's pixels to one of the page's.
            ((2340.0, 1080.0), 3.0),
        ] {
            let parts = sight(size, s, &bow());
            let (cx, cy) = (size.0 * 0.5, size.1 * 0.5);
            let dot = parts[0];
            assert!((dot.x + dot.w * 0.5 - cx).abs() <= 0.5, "{dot:?}");
            assert!((dot.y + dot.h * 0.5 - cy).abs() <= 0.5, "{dot:?}");
            assert!(dot.w >= 2.0 && dot.w <= size.1 / 200.0, "{dot:?}");
            // (The playtest's C-33: a sight of four pixels could not be found on the glass.)
            assert!(
                parts[2].x + parts[2].w - parts[1].x >= 18.0 * s,
                "{parts:?}"
            );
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
        // A musket's ball does not drop.
        let musket = SightFacts {
            falls: [2.0e-5; 2],
            ..bow()
        };
        assert_eq!(sight(size, 2.0, &musket).len(), 5);
    }

    #[test]
    fn out_of_reach_the_sight_opens_and_the_way_gives_way_under_it() {
        let size = (1920.0, 1080.0);
        let whole = sight(size, 2.0, &bow());
        let open = short_of_it(2.0, whole.clone());
        assert_eq!(open.len(), whole.len() - 1, "no dot");
        let middle = Rect::centred(size, 24.0, 24.0);
        for r in &open {
            assert!(middle.meet(*r).is_none(), "open in the middle: {r:?}");
        }
        // The way's mark over a man the sight is on, a hand above it; and one across the frame.
        assert!(sight_on(size, 2.0, Rect::new(938.0, 473.0, 44.0, 44.0)));
        assert!(!sight_on(size, 2.0, Rect::new(1200.0, 473.0, 44.0, 44.0)));
    }
}
