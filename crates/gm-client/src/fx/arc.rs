//! A bolt that is a line (LOOK.md 13.14, `shape = "link"` in a `travel`): jagged lightning from
//! where the bolt was let go to where it is, there at once and bent anew every few hundredths of
//! a second, with a short branch or two; when the bolt has ended it `stays` a blink and fades.
//! Drawn from the way the bolt flew (`wake.rs`), not from where it is alone, so that it stands
//! at the staff's head whatever the view does with the bolt itself. The own one's foot goes with
//! that head (or the empty palm) for the blink it is there; another's, and the own in the First
//! Person style, where no body is posed, stands where the bolt was let go.

use glam::Vec3;
use gm_model::fx::{Beat, Shape};

use super::recipes::{Maker, PROJECTILE, TIP};
use super::{Effects, FxMesh, Rgba};
use crate::avatars::OWN;

/// How long one of its shapes lasts, in seconds.
pub(super) const ARC_LAG: f32 = 0.045;
/// How far apart its joints are, in units, and the most parts it is broken into.
const JOINT: f32 = 24.0;
const PARTS: usize = 18;
/// How far aside of the straight line a joint stands at the most, and how far the whole is bowed.
const ASIDE: f32 = 8.0;
const BOWED: f32 = 9.0;
/// One part in so many throws a branch.
const BRANCHES: usize = 5;
/// Nearer to the eye than this it is drawn thinner and less bent, by as much as it is nearer: in
/// the First Person style it begins a hand's width from the eye.
const NEAR: f32 = 170.0;

impl Effects {
    /// Whether an own bolt that is a line is in the air: the own body is posed for its foot.
    pub(super) fn rooted(&self) -> bool {
        self.tracers.iter().any(|t| {
            let look = self
                .book
                .find(t.shot.ink.of, Beat::Travel, Maker::Verb(PROJECTILE));
            look.is_some_and(|look| {
                let mut all = self.book.layers(look);
                all.any(|d| d.layer.shape == Shape::Link)
            })
        })
    }

    /// The body `key` is posed on `points`: the own one's far end of what it holds is kept.
    pub(super) fn root_is(&mut self, key: u32, points: Option<&[Vec3]>) {
        if key == OWN {
            self.root = points.and_then(|p| Some((self.frame, *p.get(TIP)?)));
        }
    }

    /// Where the own lines stand, if a pose of this frame or the one before says so.
    pub(super) fn root(&self) -> Option<Vec3> {
        let fresh = |(frame, _): &(u64, Vec3)| frame + 1 >= self.frame;
        self.root.filter(fresh).map(|(_, at)| at)
    }
}

impl FxMesh {
    /// A jagged line from `tail` to `head`, `half` either side, facing `eye`, pointed at both
    /// ends; `lots` (from 0 to under 1 for each number asked) bend it.
    pub(super) fn arc_line(
        &mut self,
        (tail, head): (Vec3, Vec3),
        half: f32,
        eye: Vec3,
        inks: [Rgba; 2],
        lots: impl Fn(u8) -> f32,
    ) {
        let along = head - tail;
        let long = along.length();
        let side = along.cross(eye - (tail + head) * 0.5).normalize_or_zero();
        if long < 2.0 || side == Vec3::ZERO {
            return;
        }
        let parts = ((long / JOINT).ceil() as usize).clamp(2, PARTS);
        let bow = (lots(1) - 0.5) * 2.0 * BOWED * (long / 200.0).min(1.0);
        let share = |i: usize| i as f32 / parts as f32;
        // (Mostly to one side and the other in turn, now and then twice to the same, and at no
        // even steps: lightning, not a spring.)
        let mut turn = if lots(2) < 0.5 { 1.0 } else { -1.0 };
        let near = |at: Vec3| ((at - eye).length() / NEAR).min(1.0);
        let mut joint = |i: usize| {
            if i == 0 || i == parts {
                return if i == 0 { tail } else { head };
            }
            let of = |n: u8| lots(n + i as u8);
            turn = if of(100) < 0.75 { -turn } else { turn };
            let u = share(i) + (of(120) - 0.5) * 0.6 / parts as f32;
            let aside = turn * (0.25 + 0.75 * of(10)) * ASIDE;
            let on = tail + along * u;
            on + side * ((aside + bow * (u * std::f32::consts::PI).sin()) * near(on))
        };
        let thick = |at: Vec3| half * near(at);
        let ink = |u: f32| -> Rgba {
            std::array::from_fn(|c| inks[0][c] + (inks[1][c] - inks[0][c]) * u)
        };
        let mut was = joint(0);
        for i in 0..parts {
            let next = joint(i + 1);
            let (a, b) = (share(i), share(i + 1));
            let ends = (if i == 0 { 0.4 } else { 1.0 }, 1.0);
            self.part(
                (was, next),
                (thick(was) * ends.0, thick(next)),
                eye,
                [ink(a), ink(b)],
            );
            if i % BRANCHES == 2 {
                let to = if lots(40 + i as u8) < 0.5 { 1.0 } else { -1.0 };
                let out = side * (to * (5.0 + 8.0 * lots(60 + i as u8)) * near(next));
                let knee = next + along / long * (8.0 + 8.0 * lots(80 + i as u8)) + out;
                let end = knee + along / long * 12.0 + out * 0.5;
                let (root, mid) = (thick(next) * 0.7, thick(knee) * 0.5);
                self.part((next, knee), (root, mid), eye, [ink(b), ink(b)]);
                self.part((knee, end), (mid, 0.0), eye, [ink(b), ink(b)]);
            }
            was = next;
        }
    }

    /// A flat piece from `a` to `b` facing the eye, of its own half width at each end.
    fn part(&mut self, (a, b): (Vec3, Vec3), (ha, hb): (f32, f32), eye: Vec3, inks: [Rgba; 2]) {
        let side = (b - a).cross(eye - a).normalize_or_zero();
        let (sa, sb) = (side * ha, side * hb);
        self.quad(
            (a - sa, inks[0]),
            (b - sb, inks[1]),
            (b + sb, inks[1]),
            (a + sa, inks[0]),
        );
    }
}

#[cfg(test)]
mod tests {
    use gm_model::fx::{Beat, Row, lot};

    use super::super::recipes::tests::{EYE, book_of};
    use super::super::wake::Path;
    use super::super::{FxVertex, Side};
    use super::*;

    fn at(v: &FxVertex) -> Vec3 {
        Vec3::from(v.pos)
    }

    /// LOOK.md 13.14: a `link` of a travel is a broken line from where the bolt was let go to
    /// where it is, another every `ARC_LAG`, near the straight way all along; it goes on for
    /// `stays` when the bolt has ended, fainter, and is not drawn by the beat itself.
    #[test]
    fn a_bolt_of_lightning_is_a_line_from_where_it_was_let_go() {
        let fields = [
            ("shape", "link"),
            ("at", "bolt"),
            ("n", "1"),
            ("half", "1"),
            ("ink", "fire"),
            ("alpha", "0.8"),
            ("seed", "1150"),
            ("stays", "0.1"),
        ];
        let (book, look) = book_of(Beat::Travel.name(), None, &[&fields]);
        assert!(book.leaves(look));
        let mut path = Path::default();
        let from = Vec3::new(10.0, 0.0, 40.0);
        for n in 0..=10 {
            path.goes(n as f32 * 0.01, from + Vec3::X * (24.0 * n as f32));
        }
        let ctx = super::super::recipes::Ctx {
            side: Side::Own,
            harmful: true,
            damage: None,
        };
        let rooted = |root: Option<Vec3>, age: f32| {
            let mut mesh = FxMesh::default();
            let way = (&path, root);
            book.left_behind(look, way, age, &Row::default(), &ctx, EYE, &mut mesh);
            mesh.verts
        };
        let drawn = |age: f32| rooted(None, age);
        let line = drawn(0.1);
        assert!((60..=132).contains(&line.len()), "{}", line.len());
        let (lo, hi) = line.iter().fold((f32::MAX, f32::MIN), |(lo, hi), v| {
            (lo.min(v.pos[0]), hi.max(v.pos[0]))
        });
        assert!((lo - 10.0).abs() < 2.0 && (hi - 250.0).abs() < 30.0);
        let off = line.iter().map(|v| (at(v) - from).with_x(0.0).length());
        let off = off.fold(0.0_f32, f32::max);
        assert!((4.0..=45.0).contains(&off), "broken, not astray: {off}");
        assert_ne!(at(&line[7]), at(&drawn(0.05)[7]), "bent anew");
        let (after, over) = (drawn(0.15), drawn(0.21));
        assert!(after[0].color[3] < 0.5 && over.is_empty());
        // The own one's foot is at the staff's head, wherever the bolt itself was let go.
        let head = Vec3::new(4.0, -30.0, 70.0);
        assert!((at(&rooted(Some(head), 0.1)[0]) - head).length() < 1.5);
        // A hand's width from the eye it is a thread.
        let mut near = FxMesh::default();
        let white = [[1.0; 4]; 2];
        let lots = |i: u8| lot(3, 0, 0, i);
        let eye = Vec3::new(0.0, 0.0, 8.0);
        near.arc_line((Vec3::ZERO, Vec3::X * 300.0), 2.0, eye, white, lots);
        let wide = (at(&near.verts[0]) - at(&near.verts[5])).length();
        assert!(wide < 0.1, "{wide}");
    }
}
