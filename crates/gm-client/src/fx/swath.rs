//! The swath a swung weapon leaves in the air (LOOK.md 13.14, `shape = "swath"`): a ribbon
//! through where its far end has been in the last frames, as the pose had it, so that it lies
//! behind the head whatever the clip, the body and the weapon. Between its frames the ribbon
//! is rounded, for a slow frame draws a swing in four places.

use glam::Vec3;

use super::{FxMesh, Rgba};

/// Where a body's right palm and the far end of what it holds were drawn, and how long ago.
#[derive(Clone, Copy, Debug)]
pub struct Swung {
    pub age: f32,
    pub palm: Vec3,
    pub tip: Vec3,
}

/// How long it is remembered, whatever a layer asks.
pub const KEPT_SECS: f32 = 0.6;

/// How a swath is drawn: for how long each part of it stays, half its width toward the eye,
/// and from which share of the way from the palm to the head the weapon sweeps it.
#[derive(Clone, Copy, Debug)]
pub struct Swath {
    pub life: f32,
    pub half: f32,
    pub from: f32,
}

/// The pieces a stretch between two frames is rounded in.
const PIECES: u8 = 4;

impl FxMesh {
    /// The ribbon through `swung` (oldest first), facing `eye`: the plane the weapon swept in
    /// the first colour at its inner side and the second at the head, and round the head's way
    /// a soft band in the second.
    pub fn swath(&mut self, swung: &[Swung], how: &Swath, eye: Vec3, inks: [Rgba; 2]) {
        let point = |i: usize| -> (f32, Vec3, Vec3) {
            let s = &swung[i];
            (s.age, s.palm + (s.tip - s.palm) * how.from, s.tip)
        };
        let mut before: Option<Rib> = None;
        for i in 0..swung.len().saturating_sub(1) {
            let around = [i.saturating_sub(1), i, i + 1, (i + 2).min(swung.len() - 1)];
            let [a, b, c, d] = around.map(point);
            let last = i + 2 == swung.len();
            for k in 0..PIECES + u8::from(last) {
                let u = k as f32 / PIECES as f32;
                let left = 1.0 - (b.0 + (c.0 - b.0) * u) / how.life;
                if left <= 0.0 {
                    before = None;
                    continue;
                }
                let head = round([a.2, b.2, c.2, d.2], u);
                let rib = Rib {
                    inner: round([a.1, b.1, c.1, d.1], u),
                    head,
                    side: way([a.2, b.2, c.2, d.2], u)
                        .cross(eye - head)
                        .normalize_or_zero()
                        * (how.half * left),
                    left,
                };
                if let Some(was) = before {
                    self.stretch(&was, &rib, inks);
                }
                before = Some(rib);
            }
        }
    }

    fn stretch(&mut self, was: &Rib, now: &Rib, inks: [Rgba; 2]) {
        let faded = |c: Rgba, left: f32| [c[0], c[1], c[2], c[3] * left];
        self.quad(
            (was.inner, faded(inks[0], was.left)),
            (was.head, faded(inks[1], was.left)),
            (now.head, faded(inks[1], now.left)),
            (now.inner, faded(inks[0], now.left)),
        );
        let clear = faded(inks[1], 0.0);
        for to in [1.0, -1.0] {
            self.quad(
                (was.head, faded(inks[1], was.left)),
                (was.head + was.side * to, clear),
                (now.head + now.side * to, clear),
                (now.head, faded(inks[1], now.left)),
            );
        }
    }
}

/// The ribbon across at one moment: the weapon there, and how much of its life is left.
#[derive(Clone, Copy)]
struct Rib {
    inner: Vec3,
    head: Vec3,
    /// From the head to the clear edge: across the way of the arc there and not across the
    /// piece, so that two pieces share one edge and leave no slit between them.
    side: Vec3,
    left: f32,
}

/// A point between `b` and `c` on the smooth way through the four (Catmull and Rom's).
fn round([a, b, c, d]: [Vec3; 4], u: f32) -> Vec3 {
    let (u2, u3) = (u * u, u * u * u);
    (b * 2.0
        + (c - a) * u
        + (a * 2.0 - b * 5.0 + c * 4.0 - d) * u2
        + (b * 3.0 - a - c * 3.0 + d) * u3)
        * 0.5
}

/// Which way that smooth way goes at `u`.
fn way([a, b, c, d]: [Vec3; 4], u: f32) -> Vec3 {
    (c - a)
        + (a * 2.0 - b * 5.0 + c * 4.0 - d) * (2.0 * u)
        + (b * 3.0 - a - c * 3.0 + d) * (3.0 * u * u)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// LOOK.md 13.14: a swath goes through every place the head was drawn in, bright at the
    /// newest and gone where it is older than its life.
    #[test]
    fn a_swath_lies_behind_the_head() {
        let eye = Vec3::new(0.0, -200.0, 40.0);
        let swung: Vec<Swung> = (0..=10)
            .map(|i| {
                let a = (i as f32 * 18.0).to_radians();
                Swung {
                    age: (10 - i) as f32 * 0.02,
                    palm: Vec3::Z * 40.0,
                    tip: Vec3::new(-a.cos(), 0.0, a.sin()) * 40.0 + Vec3::Z * 40.0,
                }
            })
            .collect();
        let how = Swath {
            life: 0.1,
            half: 6.0,
            from: 0.5,
        };
        let mut mesh = FxMesh::default();
        mesh.swath(&swung, &how, eye, [[1.0; 4]; 2]);
        let near = |p: Vec3| {
            let far = |v: &super::super::FxVertex| (Vec3::from(v.pos) - p).length();
            mesh.verts
                .iter()
                .filter(|v| far(v) < 0.1)
                .collect::<Vec<_>>()
        };
        for s in &swung {
            let here = near(s.tip);
            assert_eq!(here.is_empty(), s.age >= 0.1, "{}", s.age);
            for v in here {
                assert!((v.color[3] - (1.0 - s.age / 0.1)).abs() < 1e-3);
            }
        }
        let half = |s: &Swung| s.palm + (s.tip - s.palm) * how.from;
        assert!(
            !near(half(&swung[10])).is_empty(),
            "from half way up the haft"
        );
        // One place is no way, and none is none.
        let mut none = FxMesh::default();
        none.swath(&swung[..1], &how, eye, [[1.0; 4]; 2]);
        none.swath(&[], &how, eye, [[1.0; 4]; 2]);
        assert!(none.verts.is_empty());
    }
}
