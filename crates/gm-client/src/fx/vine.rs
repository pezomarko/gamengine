//! A vine drawn (LOOK.md 13.14, `each = "vine"`): a stalk grown so far out of where its way
//! begins, winding round its way, thin at its tip, with leaves standing off it. What it looks
//! like at a length is the same however old it is, so it may grow, hold and go back.

use glam::Vec3;
use gm_model::fx::{BRIAR_LEAVES, BRIAR_PARTS, BRIAR_THORNS, VINE_LEAVES, VINE_PARTS};

use super::{FxMesh, Rgba};

/// A stalk as it is now.
#[derive(Clone, Copy, Debug)]
pub struct Vine {
    /// Where its way begins, and its way.
    pub foot: Vec3,
    pub way: Vec3,
    /// How much of it is out of the ground, and how far along its way it winds round once.
    pub grown: f32,
    pub winding: f32,
    /// How far from its way it winds: at its foot, and from one winding up.
    pub coil: [f32; 2],
    /// Half its width at the foot.
    pub half: f32,
    /// Where round its way it begins, in turns; and which way round it goes, 1 or -1.
    pub turn: f32,
    pub hand: f32,
}

impl Vine {
    /// The point of the stalk `s` units along its way, and the way out from its middle there.
    fn at(&self, s: f32) -> (Vec3, Vec3) {
        let across = self.way.cross(Vec3::Z).normalize_or(Vec3::X);
        let over = across.cross(self.way).normalize_or(Vec3::Y);
        let round = s / self.winding.max(1.0);
        let a = (self.turn + self.hand * round) * std::f32::consts::TAU;
        let out = across * a.cos() + over * a.sin();
        let [foot, on] = self.coil;
        let left = (1.0 - round).clamp(0.0, 1.0);
        let far = on + (foot - on) * left * left;
        (self.foot + self.way * s + out * far, out)
    }
}

/// How dark the stalk's shaded side is, how thin its tip, and a leaf's length and half its
/// width in half-widths of the stalk.
const SHADE: f32 = 0.5;
const TIP: f32 = 0.22;
const LEAF: (f32, f32) = (4.4, 1.5);
/// A thorn's length and half its width at the foot, in half-widths of the stalk, and how much
/// paler than the wood it is.
const THORN: (f32, f32) = (3.4, 0.7);
const PALER: f32 = 2.6;

fn shade(c: Rgba) -> Rgba {
    [c[0] * SHADE, c[1] * SHADE, c[2] * SHADE, c[3]]
}

impl FxMesh {
    /// The vine `v` facing `eye`: the stalk from the first colour to the second at its tip,
    /// one side of it in the shade, and its leaves in the second.
    pub fn vine(&mut self, v: &Vine, eye: Vec3, inks: [Rgba; 2]) {
        if v.grown < 0.5 {
            return;
        }
        self.stalk(v, eye, inks, VINE_PARTS);
        self.leaves(v, eye, inks[1], VINE_LEAVES);
    }

    /// The cane of a briar `v` facing `eye`: the stalk, thorns off it all along, each to
    /// another side, and few leaves.
    pub fn briar(&mut self, v: &Vine, eye: Vec3, inks: [Rgba; 2]) {
        if v.grown < 0.5 {
            return;
        }
        self.stalk(v, eye, inks, BRIAR_PARTS);
        let young = (v.grown / (v.half * 10.0)).min(1.0);
        let [r, g, b, a] = inks[0];
        let pale = [r * PALER, g * PALER, b * PALER, a];
        for k in 0..BRIAR_THORNS {
            let u = (k as f32 + 0.6) / (BRIAR_THORNS as f32 + 0.2);
            let (p, out) = v.at(v.grown * u);
            let across = v.way.cross(eye - p).normalize_or_zero();
            let to = if k % 2 == 0 { across } else { -across };
            let to = (to + out * 0.5 - v.way * 0.35).normalize_or(to);
            let long = v.half * THORN.0 * young * (1.1 - 0.5 * u);
            let foot = v.way * (v.half * THORN.1 * young);
            self.tri(
                (p - foot, inks[0]),
                (p + foot, inks[0]),
                (p + to * long, pale),
            );
        }
        self.leaves(v, eye, inks[1], BRIAR_LEAVES);
    }

    fn stalk(&mut self, v: &Vine, eye: Vec3, inks: [Rgba; 2], parts: u8) {
        let mix = |u: f32| -> Rgba {
            std::array::from_fn(|c| inks[0][c] + (inks[1][c] - inks[0][c]) * u * u)
        };
        let mut before: Option<(Vec3, Vec3, Rgba)> = None;
        for j in 0..=parts {
            let u = j as f32 / parts as f32;
            let (p, _) = v.at(v.grown * u);
            let (q, _) = v.at(v.grown * u + 0.5);
            let half = v.half * (1.0 - (1.0 - TIP) * u);
            let side = (q - p).cross(eye - p).normalize_or_zero() * half;
            let ink = mix(u);
            if let Some((p0, side0, ink0)) = before {
                self.quad(
                    (p0 - side0, ink0),
                    (p0 + side0, shade(ink0)),
                    (p + side, shade(ink)),
                    (p - side, ink),
                );
            }
            before = Some((p, side, ink));
        }
    }

    fn leaves(&mut self, v: &Vine, eye: Vec3, ink: Rgba, count: u8) {
        // (A leaf comes out as the stalk does: small while it is short.)
        let young = (v.grown / (v.half * 10.0)).min(1.0);
        let dim = shade(ink);
        for k in 0..count {
            let u = (k as f32 + 1.0) / (count as f32 + 0.35);
            let (p, out) = v.at(v.grown * u);
            let out = (out + v.way * 0.35).normalize_or(v.way);
            let long = v.half * LEAF.0 * young * (1.15 - 0.4 * u);
            let side = out.cross(eye - p).normalize_or_zero() * (long * LEAF.1 / LEAF.0);
            let (waist, tip) = (p + out * (long * 0.45), p + out * long);
            self.tri((p, ink), (waist - side, ink), (tip, ink));
            self.tri((p, dim), (tip, dim), (waist + side, dim));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EYE: Vec3 = Vec3::new(-200.0, 0.0, 60.0);

    /// LOOK.md 13.14: a vine is as long as it has grown, winds round its way at its distance
    /// (nearer or farther at the foot), and the part of it that is out does not move while
    /// more of it comes.
    #[test]
    fn a_vine_winds_round_its_way_as_it_grows() {
        let vine = Vine {
            foot: Vec3::new(10.0, 5.0, 0.0),
            way: Vec3::Z,
            grown: 30.0,
            winding: 15.0,
            coil: [16.0, 8.0],
            half: 1.5,
            turn: 0.2,
            hand: 1.0,
        };
        let far = |s: f32| (vine.at(s).0 - vine.foot).truncate().length();
        assert!((far(0.0) - 16.0).abs() < 1e-3);
        assert!((far(15.0) - 8.0).abs() < 1e-3 && (far(30.0) - 8.0).abs() < 1e-3);
        // Once round in one winding, and half round in half of one.
        assert!((vine.at(15.0).1 - vine.at(30.0).1).length() < 1e-3);
        assert!((vine.at(15.0).1 + vine.at(22.5).1).length() < 1e-3);
        let ink = [[0.1, 0.4, 0.1, 1.0], [0.4, 0.8, 0.3, 1.0]];
        let mut mesh = FxMesh::default();
        mesh.vine(&vine, EYE, ink);
        let each = gm_model::fx::Each::Vine.vertices();
        assert_eq!(mesh.verts.len(), each);
        let stalk = &mesh.verts[..VINE_PARTS as usize * 6];
        let top = stalk.iter().map(|v| v.pos[2]).fold(0.0, f32::max);
        assert!((29.0..=31.5).contains(&top), "{top}");
        let mut cane = FxMesh::default();
        cane.briar(&vine, EYE, ink);
        let each = gm_model::fx::Each::Briar.vertices();
        assert_eq!(cane.verts.len(), each);
        let mut none = FxMesh::default();
        mesh.verts.clear();
        none.vine(&Vine { grown: 0.0, ..vine }, EYE, ink);
        assert!(none.verts.is_empty(), "not out yet");
    }
}
