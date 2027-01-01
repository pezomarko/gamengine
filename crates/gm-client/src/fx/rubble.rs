//! What is thrown about and what rolls (LOOK.md 13.14, `each = "stone"` and `"billow"`,
//! 2027-01-01): a chip of stone that turns over in the air, and a ball of smoke with a light
//! crown and a dark foot. A diamond facing the eye stands for a spark; a stone has sides. A puff
//! is one tone to its rim, so many of them are a flat haze; billows over one another have a body.

use glam::{Quat, Vec3};

use super::solid::lit;
use super::{FxMesh, Rgba};

/// How long a stone's three sides are, of its size, before each loses up to a third by its lot,
/// and how far its block leans out of square.
const SIDES: [f32; 3] = [1.0, 0.78, 0.58];
const LEANS: f32 = 0.38;

/// Where a billow's shade is laid: on a round this much of its size, outside which it thins to
/// nothing; and how far its middle is lifted toward the light.
const BODY: f32 = 0.62;
const CROWN: f32 = 0.2;

impl FxMesh {
    /// A chip of stone at `at`, `r` from its middle, turned `turn` turns about an axis of its own:
    /// the first colour on the sides in the light, the second on those in the shade.
    pub fn stone(
        &mut self,
        at: Vec3,
        r: f32,
        turn: f32,
        eye: Vec3,
        inks: [Rgba; 2],
        lots: impl Fn(u8) -> f32,
    ) {
        let axis = Vec3::new(lots(0) - 0.5, lots(1) - 0.5, lots(2) - 0.5);
        let about = Quat::from_axis_angle(
            axis.normalize_or(Vec3::X),
            (turn + lots(3)) * std::f32::consts::TAU,
        );
        let long = |i: usize| r * SIDES[i] * (1.0 - 0.33 * lots(4 + i as u8));
        let a = about * Vec3::X * long(0);
        let b = about * (Vec3::Y * long(1) + Vec3::X * (LEANS * long(0) * (lots(7) - 0.5) * 2.0));
        let c = about * (Vec3::Z * long(2) + Vec3::Y * (LEANS * long(1) * (lots(8) - 0.5) * 2.0));
        for (out, u, v) in [(a, b, c), (b, c, a), (c, a, b)] {
            let normal = u.cross(v);
            let normal = normal * normal.dot(out).signum();
            // (Of two opposite sides one is turned to the eye, unless both are on edge.)
            let to = eye - at;
            let side = match normal.normalize_or_zero() {
                n if n.dot(to) > out.dot(n).abs() => 1.0,
                n if -n.dot(to) > out.dot(n).abs() => -1.0,
                _ => continue,
            };
            let (middle, normal) = (at + out * side, normal * side);
            let light = 0.5
                + 0.5
                    * normal
                        .normalize_or_zero()
                        .dot(super::solid::LIGHT.normalize());
            let ink: Rgba = std::array::from_fn(|i| inks[1][i] + (inks[0][i] - inks[1][i]) * light);
            let ink = lit(ink, normal, 0.08);
            self.quad(
                (middle - u - v, ink),
                (middle + u - v, ink),
                (middle + u + v, ink),
                (middle - u + v, ink),
            );
        }
    }

    /// A ball of smoke at `at`, `r` across to where it ends, turned `turn` turns: the first
    /// colour on its crown, the second at its foot, thinning to nothing at its rim.
    pub fn billow(&mut self, at: Vec3, r: f32, turn: f32, eye: Vec3, inks: [Rgba; 2]) {
        let to = (eye - at).normalize_or(Vec3::X);
        let right = to.cross(Vec3::Z).normalize_or(Vec3::Y);
        let up = right.cross(to).normalize_or(Vec3::Z);
        let [crown, foot] = inks;
        // How light it is at so much of its height, from -1 at its foot to 1 at its crown.
        let shade = |h: f32, covers: f32| -> Rgba {
            let u = (0.5 + 0.5 * h).clamp(0.0, 1.0);
            let mut c: Rgba = std::array::from_fn(|i| foot[i] + (crown[i] - foot[i]) * u);
            c[3] *= covers;
            c
        };
        let round = |k: usize, far: f32| {
            let (sin, cos) = ((k % 6) as f32 / 6.0 * std::f32::consts::TAU
                + turn * std::f32::consts::TAU)
                .sin_cos();
            (at + right * (cos * r * far) + up * (sin * r * far), sin)
        };
        let middle = (at + up * (r * CROWN), shade(0.55, 1.0));
        for k in 0..6 {
            let ((a, ha), (b, hb)) = (round(k, BODY), round(k + 1, BODY));
            let ((c, _), (d, _)) = (round(k, 1.0), round(k + 1, 1.0));
            let (ia, ib) = (shade(ha, 0.8), shade(hb, 0.8));
            let (ic, id) = (shade(ha, 0.0), shade(hb, 0.0));
            self.tri(middle, (a, ia), (b, ib));
            self.quad((a, ia), (b, ib), (d, id), (c, ic));
        }
    }
}

#[cfg(test)]
mod tests {
    use gm_model::fx::Each;

    use super::*;

    /// A stone shows its three sides or fewer and stays inside its size; a billow is as many
    /// vertices as the table counts, lighter at its crown than at its foot, and its rim is clear.
    #[test]
    fn a_stone_and_a_billow_are_no_more_than_the_table_says() {
        let eye = Vec3::new(-300.0, 40.0, 180.0);
        let inks = [[1.0, 1.0, 1.0, 0.9], [0.1, 0.1, 0.1, 0.9]];
        for n in 0..24u8 {
            let mut mesh = FxMesh::default();
            let lots = |i: u8| gm_model::fx::lot(7, n, 0, 48 + i);
            mesh.stone(Vec3::ZERO, 4.0, f32::from(n) * 0.07, eye, inks, lots);
            assert!((6..=Each::Stone.vertices()).contains(&mesh.verts.len()));
            let far = mesh.verts.iter().map(|v| Vec3::from(v.pos).length());
            assert!(far.fold(0.0, f32::max) < 4.0 * 2.1);
        }
        let mut mesh = FxMesh::default();
        mesh.billow(Vec3::ZERO, 20.0, 0.13, eye, inks);
        assert_eq!(mesh.verts.len(), Each::Billow.vertices());
        let light = |up: bool| {
            let side = mesh.verts.iter().filter(|v| (v.pos[2] > 4.0) == up);
            let seen = side.filter(|v| v.color[3] > 0.1).map(|v| v.color[0]);
            seen.fold((0.0, 0), |(sum, n), c| (sum + c, n + 1))
        };
        let (crown, foot) = (light(true), light(false));
        assert!(crown.0 / crown.1 as f32 > 1.3 * foot.0 / foot.1 as f32);
        assert!(mesh.verts.iter().any(|v| v.color[3] == 0.0));
    }
}
