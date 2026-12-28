//! An emblem drawn (LOOK.md 13.14, `shape = "emblem"`): a picture as a flat mesh facing the eye,
//! see-through, that flashes white. Unlit triangles of the effects' one draw, like every
//! other shape: the effects have no texture, so a picture is built here, to read as the icon
//! of the ability it stands for does.

use glam::Vec3;
use gm_model::fx::Picture;

use super::{FxMesh, Rgba};

/// The right half of a knight's shield, from the middle of its top to its point, in half
/// heights (x to the right, y up): the outline of the icon `ab_will_of_steel`.
const SHIELD: [(f32, f32); 9] = [
    (0.0, 1.0),
    (0.26, 0.82),
    (0.54, 0.71),
    (0.80, 0.66),
    (0.81, 0.24),
    (0.74, -0.14),
    (0.56, -0.50),
    (0.30, -0.80),
    (0.0, -1.0),
];
/// How much of the outline the field inside the rim is; the boss's radius and its cap's.
const FIELD: f32 = 0.84;
const BOSS: (f32, f32) = (0.23, 0.15);
/// How bright the shield is where the light falls on it and where it does not: the rim's outer
/// and inner edge, the field's two halves, the boss's edge.
const RIM: (f32, f32) = (1.0, 0.62);
const HALVES: (f32, f32) = (1.0, 0.78);
const BOSS_EDGE: f32 = 0.5;
/// What a flash adds to how much the picture covers, and how near white it brings it.
const FLASH_COVERS: f32 = 0.35;
const FLASH_WHITE: f32 = 0.75;

fn flashed(ink: Rgba, shade: f32, flash: f32) -> Rgba {
    let white = flash * FLASH_WHITE;
    let lit = |c: f32| c * shade * (1.0 - white) + white;
    // (Of what it covers now: one that has faded out does not flash.)
    let covers = ink[3] * (1.0 + flash * FLASH_COVERS / ink[3].max(FLASH_COVERS));
    [lit(ink[0]), lit(ink[1]), lit(ink[2]), covers.min(1.0)]
}

impl FxMesh {
    /// The picture at `at`, facing `eye`, `r` half its height, in its two colours, `flash` of
    /// the way to white. An eye within twice its size sees it thinner and one inside it not
    /// at all: a first person's own does not cover his view.
    pub fn emblem(
        &mut self,
        picture: Picture,
        at: Vec3,
        r: f32,
        eye: Vec3,
        inks: [Rgba; 2],
        flash: f32,
    ) {
        let near = ((eye - at).length() / r.max(1e-3) - 1.0).clamp(0.0, 1.0);
        let [field, rim] = inks.map(|c| [c[0], c[1], c[2], c[3] * near]);
        if near <= 0.0 || r <= 0.0 {
            return;
        }
        let to = (eye - at).normalize_or(Vec3::X);
        let right = to.cross(Vec3::Z).normalize_or(Vec3::Y) * -1.0;
        let up = to.cross(right).normalize_or(Vec3::Z);
        let p = |x: f32, y: f32| at + (right * x + up * y) * r;
        match picture {
            Picture::Shield => self.shield(p, [field, rim], flash),
        }
    }

    fn shield(&mut self, p: impl Fn(f32, f32) -> Vec3, [field, rim]: [Rgba; 2], flash: f32) {
        let edge = |shade| flashed(rim, shade, flash);
        for (side, half) in [(-1.0, HALVES.0), (1.0, HALVES.1)] {
            // (Lighter at the top of each half than at its foot.)
            let plate = |y: f32| flashed(field, half * (0.88 + 0.12 * y), flash);
            for pair in SHIELD.windows(2) {
                let [(x0, y0), (x1, y1)] = [pair[0], pair[1]].map(|(x, y)| (x * side, y));
                let (outer, inner) = (edge(RIM.0), edge(RIM.1));
                let (in0, in1) = ((x0 * FIELD, y0 * FIELD), (x1 * FIELD, y1 * FIELD));
                self.quad(
                    (p(x0, y0), outer),
                    (p(x1, y1), outer),
                    (p(in1.0, in1.1), inner),
                    (p(in0.0, in0.1), inner),
                );
                self.tri(
                    (p(0.0, 0.0), plate(0.0)),
                    (p(in0.0, in0.1), plate(in0.1)),
                    (p(in1.0, in1.1), plate(in1.1)),
                );
            }
        }
        let on = |k: usize, r: f32| {
            let (sin, cos) = (k as f32 * std::f32::consts::TAU / 12.0).sin_cos();
            p(cos * r, sin * r)
        };
        for k in 0..12 {
            let (dark, lit) = (edge(BOSS_EDGE), edge(1.0));
            self.quad(
                (on(k, BOSS.0), dark),
                (on(k + 1, BOSS.0), dark),
                (on(k + 1, BOSS.1), lit),
                (on(k, BOSS.1), lit),
            );
            self.tri(
                (p(-0.03, 0.04), lit),
                (on(k, BOSS.1), lit),
                (on(k + 1, BOSS.1), lit),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::recipes::shipped_manifest;
    use super::super::{Effects, Fighter, Of, Side};
    use super::*;
    use gm_core::sim::anim;

    const AT: Vec3 = Vec3::new(10.0, 20.0, 40.0);
    const INKS: [Rgba; 2] = [[0.3, 0.4, 0.6, 0.45], [0.7, 0.8, 0.9, 0.7]];

    fn shield(r: f32, eye: Vec3, flash: f32) -> FxMesh {
        let mut mesh = FxMesh::default();
        mesh.emblem(Picture::Shield, AT, r, eye, INKS, flash);
        mesh
    }

    /// It stands upright in the plane facing the eye, twice `r` high, its point down; it is
    /// see-through and a flash whitens it; an eye inside it is not blinded.
    #[test]
    fn a_shield_faces_the_eye_and_flashes() {
        let eye = Vec3::new(200.0, -60.0, 120.0);
        let mesh = shield(40.0, eye, 0.0);
        assert_eq!(mesh.verts.len(), 16 * 9 + 12 * 9);
        let to = (eye - AT).normalize();
        let ways: Vec<Vec3> = mesh.verts.iter().map(|v| Vec3::from(v.pos) - AT).collect();
        assert!(ways.iter().all(|w| w.dot(to).abs() < 1e-3));
        let up = (Vec3::Z - to * to.z).normalize();
        let heights = ways.iter().map(|w| w.dot(up));
        let (lo, hi) = heights.fold((0.0_f32, 0.0_f32), |(l, h), y| (l.min(y), h.max(y)));
        assert!((lo + 40.0).abs() < 1e-2 && (hi - 40.0).abs() < 1e-2);
        let point = ways
            .iter()
            .min_by(|a, b| a.dot(up).total_cmp(&b.dot(up)))
            .unwrap();
        assert!((*point - up * -40.0).length() < 1e-2, "its point is down");
        let sum = |m: &FxMesh, c: usize| m.verts.iter().map(|v| v.color[c]).sum::<f32>();
        let bright = shield(40.0, eye, 1.0);
        for c in 0..4 {
            assert!(sum(&bright, c) > sum(&mesh, c) * 1.2, "{c}");
        }
        assert!(shield(40.0, AT + Vec3::X * 20.0, 1.0).verts.is_empty());
    }

    /// Will of Steel on another body: made on the one tick of its cast, once, it goes with the
    /// body that walks off, stands before it toward the eye, and is gone after a second. The
    /// own body's is made by its prediction alone (`on_himself`).
    #[test]
    fn what_a_body_puts_on_itself_shows_once_and_goes_with_it() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
        let pack = gm_content::load_dir(std::path::Path::new(dir), gm_core::tick::TickRate::TOWN)
            .expect("the content");
        let of = Of::acting(pack.find("will_of_steel").expect("the row") + 1);
        let eye = Vec3::new(-220.0, 0.0, 160.0);
        for (side, shows) in [(Side::Foe, true), (Side::Own, false)] {
            let mut fx = Effects::default();
            fx.know(Some(&shipped_manifest()), Some(&pack));
            for n in 0..70 {
                let mut mesh = FxMesh::default();
                let feet = Vec3::X * (n as f32 * 5.0);
                fx.begin(1.0 / 64.0);
                let cast = (2..5).contains(&n);
                if cast {
                    fx.acting(9, of, 0.0);
                }
                let body = Fighter {
                    key: 9,
                    feet,
                    chest: 32.0,
                    yaw: 0.0,
                    anim: if cast { anim::CAST } else { anim::IDLE },
                    swing: None,
                    side,
                    health: None,
                };
                fx.fighter(&body, &mut mesh);
                fx.draw(eye, &mut mesh);
                fx.end();
                let drawn = !mesh.verts.is_empty();
                // (The last hundredths have faded to nothing.)
                if !(60..66).contains(&n) {
                    let there = shows && (2..60).contains(&n);
                    assert_eq!(drawn, there, "{side:?}, frame {n}");
                }
                let far =
                    |v: &super::super::FxVertex| (Vec3::from(v.pos) - feet).truncate().length();
                assert!(mesh.verts.iter().all(|v| far(v) < 60.0), "frame {n}");
            }
        }
    }
}
