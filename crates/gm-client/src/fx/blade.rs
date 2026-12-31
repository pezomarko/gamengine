//! What a blade leaves and what is thrown of one (LOOK.md 13.14): a crescent of light in the
//! air (`shape = "crescent"`), a knife in flight or stuck (`shape = "knife"`), and a shield
//! that comes apart (`shape = "emblem"`, `apart`). Unlit triangles of the effects' one draw,
//! like every other shape.

use glam::Vec3;

use super::emblem::{FIELD, HALVES, RIM, SHIELD, flashed};
use super::{FxMesh, Rgba};

/// Half the arc a crescent lies on, in degrees, and in how many pieces it is drawn; its bright
/// rim's share of its thickness.
const HALF_ARC: f32 = 72.0;
const PIECES: u8 = 12;
const RIM_SHARE: f32 = 0.13;

/// A crescent as a frame has it.
#[derive(Clone, Copy, Debug)]
pub struct Moon {
    pub at: Vec3,
    /// The way it bulges.
    pub way: Vec3,
    /// Half of how far its horns are apart, how thick it is in its middle, and how far behind
    /// its place it is drawn, back along its way.
    pub span: f32,
    pub thick: f32,
    pub behind: f32,
    /// Turned so far about its way (0: level, its horns to the left and the right), and its
    /// bulge tipped so far out of its way, both in radians.
    pub roll: f32,
    pub lean: f32,
    /// The share of it there is, from its right (or lower) horn on.
    pub swept: f32,
}

impl FxMesh {
    /// A thin moon: its inner edge in the first colour, its outer in the second, with a rim
    /// along the outer one that faces `eye`, so that it is seen edge on too.
    pub fn crescent(&mut self, m: &Moon, eye: Vec3, inks: [Rgba; 2]) {
        if m.swept <= 0.0 || m.span <= 0.0 {
            return;
        }
        let left = Vec3::Z.cross(m.way).normalize_or(Vec3::Y);
        let up = m.way.cross(left);
        let side = left * m.roll.cos() + up * m.roll.sin();
        let over = m.way.cross(side);
        let bulge = m.way * m.lean.cos() + over * m.lean.sin();
        let most = HALF_ARC.to_radians();
        let round = m.span / most.sin();
        let middle = m.at - m.way * m.behind - bulge * round;
        // (`u` from horn to horn; thick in the middle, nothing at either.)
        let rib = |u: f32| {
            let a = most * (2.0 * u - 1.0);
            let dir = side * a.sin() + bulge * a.cos();
            let full = 1.0 - (2.0 * u - 1.0).powi(2);
            let outer = middle + dir * round;
            (outer, outer - bulge * (m.thick * full), full)
        };
        let [inner, outer] = inks;
        let at = |c: Rgba, k: f32| [c[0], c[1], c[2], c[3] * k.clamp(0.0, 1.0)];
        for i in 0..PIECES {
            let step = |i: u8| i as f32 / PIECES as f32;
            let (u, v) = (step(i).min(m.swept), step(i + 1).min(m.swept));
            if v <= u {
                break;
            }
            let ((a, b, ka), (c, d, kc)) = (rib(u), rib(v));
            let (lit_a, lit_c) = (at(outer, 0.35 + ka), at(outer, 0.35 + kc));
            self.quad((a, lit_a), (c, lit_c), (d, inner), (b, inner));
            let half = m.thick * RIM_SHARE * (0.25 + 0.75 * (ka + kc) * 0.5);
            self.streak(a, c, half, eye, lit_a, lit_c);
        }
    }

    /// A knife `long` from butt to point, its blade `half` either side: its middle at `at` and
    /// `turn` radians over from pointing along `way`, or, with no turn, stuck: its point a
    /// little past `at`.
    pub fn knife(
        &mut self,
        at: Vec3,
        way: Vec3,
        (long, half): (f32, f32),
        turn: Option<f32>,
        eye: Vec3,
        inks: [Rgba; 2],
    ) {
        let over = (Vec3::Z - way * way.z).normalize_or(Vec3::X);
        let (axis, middle) = match turn {
            Some(a) => (way * a.cos() - over * a.sin(), at),
            None => (way, at - way * (long * 0.32)),
        };
        let side = axis.cross(eye - middle).normalize_or(over);
        let p = |along: f32, out: f32| middle + axis * (along * long) + side * (out * half);
        let dim = |c: Rgba, k: f32| [c[0] * k, c[1] * k, c[2] * k, c[3]];
        let [wood, steel] = inks;
        let mut plank = |(a, b): (f32, f32), out: f32, ink: Rgba| {
            self.quad(
                (p(a, -out), ink),
                (p(b, -out), ink),
                (p(b, out), ink),
                (p(a, out), ink),
            );
        };
        plank((-0.5, -0.12), 0.55, wood);
        plank((-0.52, -0.46), 0.8, dim(steel, 0.55));
        plank((-0.14, -0.08), 1.7, dim(steel, 0.55));
        // (Its edge's half bright, its back's half darker.)
        for (out, k) in [(-1.0, 1.0), (1.0, 0.62)] {
            let ink = dim(steel, k);
            self.quad(
                (p(-0.08, 0.0), ink),
                (p(-0.08, out), ink),
                (p(0.26, out), ink),
                (p(0.26, 0.0), ink),
            );
            self.tri((p(0.26, 0.0), ink), (p(0.26, out), ink), (p(0.5, 0.0), ink));
        }
    }
}

/// Where a shield is struck, whence its cracks run, and the corners of its whole outline (the
/// right half from the top, then the left from the point up) they run to.
const STRUCK: (f32, f32) = (0.07, 0.12);
const CRACKS: [usize; 7] = [1, 3, 5, 7, 10, 12, 14];
/// How far along its way each crack turns, and how far to its side, in half heights.
const JAGS: [(f32, f32); 7] = [
    (0.55, 0.10),
    (0.42, -0.12),
    (0.58, 0.11),
    (0.46, -0.10),
    (0.55, 0.13),
    (0.40, -0.10),
    (0.52, 0.12),
];
/// Each piece's lot: how far and how fast it turns, from 0 to 1.
const LOTS: [f32; 14] = [
    0.62, 0.17, 0.88, 0.41, 0.95, 0.28, 0.73, 0.09, 0.81, 0.35, 0.54, 1.0, 0.22, 0.67,
];
/// Under this much apart a shield is only cracked: the dark shows through between its pieces.
const CRACKED: f32 = 0.3;

impl FxMesh {
    /// The shield of `emblem` in its pieces, `apart` of the way flown: cracked while that is
    /// little; at 1 each a half to one and a half shield's height off, turned and sunk.
    pub(super) fn broken_shield(
        &mut self,
        p: impl Fn(f32, f32) -> Vec3,
        [field, rim]: [Rgba; 2],
        flash: f32,
        apart: f32,
    ) {
        let whole: [(f32, f32); 16] = std::array::from_fn(|i| match i {
            0..=8 => SHIELD[i],
            _ => (-SHIELD[16 - i].0, SHIELD[16 - i].1),
        });
        let v = |(x, y): (f32, f32)| glam::Vec2::new(x, y);
        let struck = v(STRUCK);
        let behind = (1.0 - apart / CRACKED).max(0.0);
        if behind > 0.0 {
            let dark = [
                field[0] * 0.08,
                field[1] * 0.08,
                field[2] * 0.08,
                rim[3] * behind,
            ];
            for i in 0..16 {
                let (a, b) = (whole[i], whole[(i + 1) % 16]);
                self.tri(
                    (p(0.0, 0.0), dark),
                    (p(a.0, a.1), dark),
                    (p(b.0, b.1), dark),
                );
            }
        }
        let jag = |i: usize| {
            let to = v(whole[CRACKS[i]]) - struck;
            struck + to * JAGS[i].0 + to.perp().normalize_or_zero() * JAGS[i].1
        };
        let plate = |q: glam::Vec2| {
            let half = if q.x < 0.0 { HALVES.0 } else { HALVES.1 };
            flashed(field, half * (0.88 + 0.12 * q.y), flash)
        };
        for i in 0..CRACKS.len() {
            let next = (i + 1) % CRACKS.len();
            let (from, mut to) = (CRACKS[i], CRACKS[next]);
            if to < from {
                to += 16;
            }
            // (What lies between two cracks is two pieces: a splinter by where it was struck,
            // and a plate with its part of the rim.)
            let inner = vec![struck, jag(i), jag(next)];
            let edge: Vec<glam::Vec2> = (from..=to).map(|k| v(whole[k % 16])).collect();
            let mut outer = vec![jag(i)];
            outer.extend(edge.iter().map(|q| *q * FIELD));
            outer.push(jag(next));
            for (which, (piece, edge)) in [(inner, &[][..]), (outer, &edge[..])]
                .into_iter()
                .enumerate()
            {
                let lot = LOTS[i * 2 + which];
                let heart = piece.iter().sum::<glam::Vec2>() / piece.len() as f32;
                let off = (heart - struck).normalize_or(glam::Vec2::Y) * (0.5 + lot) * apart;
                let off = off - glam::Vec2::Y * (0.9 * apart * apart);
                let spin = if i % 2 == 0 { 1.0 } else { -1.0 } * (0.6 + 1.8 * lot) * apart;
                let tumble = (apart * (0.5 + lot) * 2.2).cos();
                let (sin, cos) = spin.sin_cos();
                let flown = |q: glam::Vec2| {
                    let d = q - heart;
                    let d = glam::Vec2::new(d.x * tumble, d.y);
                    let q =
                        heart + off + glam::Vec2::new(d.x * cos - d.y * sin, d.x * sin + d.y * cos);
                    p(q.x, q.y)
                };
                for k in 0..piece.len() {
                    let (a, b) = (piece[k], piece[(k + 1) % piece.len()]);
                    self.tri(
                        (flown(heart), plate(heart)),
                        (flown(a), plate(a)),
                        (flown(b), plate(b)),
                    );
                }
                let (lit, shade) = (flashed(rim, RIM.0, flash), flashed(rim, RIM.1, flash));
                for pair in edge.windows(2) {
                    self.quad(
                        (flown(pair[0]), lit),
                        (flown(pair[1]), lit),
                        (flown(pair[1] * FIELD), shade),
                        (flown(pair[0] * FIELD), shade),
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::recipes::shipped_manifest;
    use super::super::recipes::tests::{book_of, drawn};
    use super::super::recipes::{MELEE, Maker, PROJECTILE, Pass};
    use super::super::{Effects, Fighter, Of, Side};
    use super::*;
    use crate::avatars::OWN;
    use gm_core::sim::anim;
    use gm_model::fx::Beat;

    const EYE: Vec3 = Vec3::new(-220.0, 0.0, 160.0);
    const INKS: [Rgba; 2] = [[0.2, 0.3, 0.6, 0.4], [0.8, 0.9, 1.0, 0.9]];

    fn points(mesh: &FxMesh) -> Vec<Vec3> {
        mesh.verts.iter().map(|v| Vec3::from(v.pos)).collect()
    }

    /// LOOK.md 13.14: a crescent is as wide as its span and bulges the way it goes; half of it
    /// swept is the half of its right; rolled over on its way it stands up.
    #[test]
    fn a_crescent_bulges_the_way_it_goes() {
        let moon = Moon {
            at: Vec3::ZERO,
            way: Vec3::X,
            span: 40.0,
            thick: 16.0,
            behind: 0.0,
            roll: 0.0,
            lean: 0.0,
            swept: 1.0,
        };
        let of = |m: &Moon| {
            let mut mesh = FxMesh::default();
            mesh.crescent(m, EYE, INKS);
            points(&mesh)
        };
        let most = |p: &[Vec3], f: fn(&Vec3) -> f32| p.iter().map(f).fold(f32::MIN, f32::max);
        let whole = of(&moon);
        assert!((most(&whole, |p| p.y) - 40.0).abs() < 3.0);
        assert!((most(&whole, |p| -p.y) - 40.0).abs() < 3.0);
        assert!(most(&whole, |p| p.x) < 3.0 && most(&whole, |p| -p.x) > 16.0);
        let half = of(&Moon { swept: 0.5, ..moon });
        assert!(most(&half, |p| p.y) < 3.0 && most(&half, |p| -p.y) > 37.0);
        let stood = of(&Moon {
            roll: std::f32::consts::FRAC_PI_2,
            ..moon
        });
        assert!(most(&stood, |p| p.z) > 37.0 && most(&stood, |p| p.y.abs()) < 6.0);
        assert!(of(&Moon { swept: 0.0, ..moon }).is_empty());
    }

    /// A knife stuck stands with its point in its place and its butt back the way it came; one
    /// that turns has its middle there, whatever way it points.
    #[test]
    fn a_knife_sticks_by_its_point_and_turns_about_its_middle() {
        let ends = |turn: Option<f32>| {
            let mut mesh = FxMesh::default();
            mesh.knife(Vec3::ZERO, Vec3::X, (27.0, 3.0), turn, EYE, INKS);
            let xs = points(&mesh).into_iter().map(|p| p.x);
            xs.fold((0.0_f32, 0.0_f32), |(a, b), x| (a.min(x), b.max(x)))
        };
        let (butt, point) = ends(None);
        assert!(
            (3.0..6.0).contains(&point) && butt < -21.0,
            "{butt} {point}"
        );
        let (a, b) = ends(Some(0.0));
        assert!((b - 13.5).abs() < 0.1 && (a + 14.0).abs() < 0.5, "{a} {b}");
        let (a, b) = ends(Some(std::f32::consts::PI));
        assert!((a + 13.5).abs() < 0.1 && (b - 14.0).abs() < 0.5, "{a} {b}");
    }

    /// A shield's pieces are where the shield is while it is only cracked, and well off it as
    /// they have flown.
    #[test]
    fn a_shield_comes_apart() {
        let far = |apart: &str| {
            let (book, look) = book_of(
                "hit",
                Some("1"),
                &[&[
                    ("shape", "emblem"),
                    ("at", "hit"),
                    ("picture", "shield"),
                    ("r", "20"),
                    ("ink", "steel"),
                    ("apart", apart),
                ]],
            );
            let verts = drawn(&book, look, 0.1, 1.0, Pass::Unposed);
            let at = Vec3::new(10.0, 20.0, 30.0);
            let off = verts.iter().map(|v| (Vec3::from(v.pos) - at).length());
            (verts.len(), off.fold(0.0_f32, f32::max))
        };
        let (whole, cracked, flown) = (far("0"), far("0.08"), far("1"));
        assert!(cracked.0 > whole.0, "its pieces");
        assert!(
            (cracked.1 - whole.1).abs() < 5.0,
            "{} {}",
            cracked.1,
            whole.1
        );
        assert!(flown.1 > whole.1 + 15.0, "{} {}", flown.1, whole.1);
    }

    fn content() -> (Effects, gm_core::build::ContentPack) {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
        let pack = gm_content::load_dir(std::path::Path::new(dir), gm_core::tick::TickRate::TOWN)
            .expect("the content");
        let mut fx = Effects::default();
        fx.know(Some(&shipped_manifest()), Some(&pack));
        (fx, pack)
    }

    /// A frame of a body with the statuses `mask`: how much was drawn.
    fn frame(fx: &mut Effects, (key, side): (u32, Side), mask: u32) -> usize {
        let mut mesh = FxMesh::default();
        fx.begin(1.0 / 64.0);
        let body = Fighter {
            key,
            feet: Vec3::ZERO,
            chest: 32.0,
            yaw: 0.0,
            anim: anim::IDLE,
            swing: None,
            side,
            health: None,
        };
        fx.fighter(&body, &mut mesh);
        fx.carries(&body, mask, &mut mesh);
        fx.draw(EYE, &mut mesh);
        fx.end();
        mesh.verts.len()
    }

    /// Stealth is seen by who carries it and by nobody else: nothing is drawn on another's
    /// body and its colours and the share of it drawn stay, until it breaks; his own body is
    /// thinned while it lasts and whole again after.
    #[test]
    fn a_hidden_body_is_marked_to_itself_alone() {
        let bit = 1 << gm_core::vocab::Status::Stealth as u32;
        for (key, side) in [(OWN, Side::Own), (9, Side::Foe), (9, Side::Friend)] {
            let (mut fx, _) = content();
            for n in 0..200 {
                let on = (10..130).contains(&n);
                let drawn = frame(&mut fx, (key, side), if on { bit } else { 0 });
                let share = fx.own_drawn();
                match n {
                    40..130 if side == Side::Own => {
                        assert!(drawn > 0 && (0.4..0.7).contains(&share), "{share}");
                    }
                    0..130 if side != Side::Own => {
                        assert_eq!((drawn, share), (0, 1.0), "{side:?}, frame {n}");
                        assert_eq!(fx.tint(key), [1.0; 3]);
                    }
                    132..150 => assert!(drawn > 0 && share == 1.0, "a shimmer, frame {n}"),
                    180.. => assert_eq!((drawn, share), (0, 1.0)),
                    _ => {}
                }
            }
        }
    }

    /// Which rows' later hits are the pulses of a bleeding (drawn as the plain spark, not as
    /// the blow again): those that lay one.
    #[test]
    fn a_row_that_leaves_a_bleeding_is_known() {
        let (fx, pack) = content();
        let of = |key: &str| Of::acting(pack.find(key).expect("the row") + 1);
        assert!(fx.book.bleeds(of("shadow_slash")));
        assert!(!fx.book.bleeds(of("break_armor")) && !fx.book.bleeds(of("pommel")));
    }

    /// None of these rows' beats is over 5,514 vertices at any time: what each draws through
    /// its life, and its swaths as they are at sixty frames a second.
    #[test]
    fn no_blade_s_effect_is_over_the_line() {
        let (fx, pack) = content();
        let rows = [
            ("illusion_slash", PROJECTILE),
            ("break_armor", MELEE),
            ("pommel", MELEE),
            ("shadow_slash", MELEE),
            ("vanish", MELEE),
            ("slip", MELEE),
            ("throwing_knife", PROJECTILE),
        ];
        let m = shipped_manifest();
        for (key, verb) in rows {
            let of = Of::acting(pack.find(key).expect("the row") + 1);
            let entry = m.fx.iter().find(|r| r.key == key).expect("its recipe");
            let mut most = (0, "");
            for b in &entry.beats {
                let beat = Beat::named(&b.beat).expect("a beat");
                let look = fx.book.find(of, beat, Maker::Verb(verb)).expect("a look");
                let swaths = b.layers.iter().filter_map(|l| {
                    let get = |n: &str| Some(&l.iter().find(|f| f.name == n)?.value);
                    let life: f32 = get("life")?.parse().ok()?;
                    (get("shape")? == "swath").then_some((life * 60.0).ceil() as usize * 4 * 18)
                });
                let swaths: usize = swaths.sum();
                for i in 0..60 {
                    let t = i as f32 * 0.02;
                    let of_pass = |pass| drawn(&fx.book, look, t, 1.3, pass).len();
                    let all = swaths + of_pass(Pass::Unposed) + of_pass(Pass::Posed(None));
                    if all > most.0 {
                        most = (all, beat.name());
                    }
                }
            }
            println!("{key}: {} vertices at most, its {}", most.0, most.1);
            assert!((1..=5514).contains(&most.0), "{key}: {most:?}");
        }
    }
}
