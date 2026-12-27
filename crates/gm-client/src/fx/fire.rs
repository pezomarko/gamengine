//! The fires of a map or a land as they are drawn (LOOK.md 13.16): the coals' glints and
//! the embers, and a flame of its own shape over every fire that has one, with a thread of
//! smoke rising from it and thinning as it goes, so that a fire is seen to burn by day: from
//! the road at 30 m the flame, and from 150 m the smoke, which is what the eye finds first in
//! daylight. Everything is sized by what burns (a candle, a torch, a brazier, a campfire, a
//! beacon), unlit, blended, a few dozen triangles a fire in the frame's one batch of effects,
//! and no texture.

use glam::Vec3;

use super::{FxMesh, Rgba};

/// A fire's bed as the app gathers it (`App::fires`): where it is, which way its mouth looks
/// (a forge's), how wide its bed is, and how tall its glints stand (0 for a bed of coals, a
/// forge's or a campfire's; a `gm_flame` of size `s` is `s` wide and `1.8 s` tall).
pub type Bed = (Vec3, f32, f32, f32);

/// The beds of a map's fires (`App::fires`, `beds_of`): its forges' coals behind the mouth,
/// a hand over the hearth's floor, as wide as the hearth; its campfires' on the ground, a
/// third as wide; and its `gm_flame`s where they stand (a torch's, size 1, a third of a
/// campfire's across, and a tongue where theirs are beds of coals).
pub fn beds(forges: &[gm_bsp::ForgePost], camps: &[Vec3], flames: &[gm_bsp::Flame]) -> Vec<Bed> {
    let forges = forges.iter().map(|f| {
        let yaw = f.yaw.to_radians();
        let facing = Vec3::new(yaw.cos(), yaw.sin(), 0.0);
        (f.origin - facing * 40.0 + Vec3::Z * 20.0, yaw, 9.0, 0.0)
    });
    let camps = camps.iter().map(|&c| (c + Vec3::Z * 4.0, 0.0, 3.0, 0.0));
    let flames = flames.iter().map(|f| (f.origin, 0.0, f.size, 1.8 * f.size));
    forges.chain(camps).chain(flames).collect()
}

/// The beds of a map's fires, for a frame drawn without the app (`headless.rs`).
#[cfg(not(target_arch = "wasm32"))]
pub fn beds_of(bsp: &gm_bsp::Bsp) -> Vec<Bed> {
    beds(
        &bsp.forge_posts(),
        &bsp.points("gm_campfire"),
        &bsp.flames(),
    )
}

/// The coals' glints and the embers are drawn this near the eye, units (50 m): past it they
/// are less than a pixel.
const GLINTS_REACH: f32 = 1600.0;
/// The size a campfire's bed burns at where no `gm_flame` stands on it (a land's campfire is
/// 1.6, its flame and its bed in one place).
const CAMP: f32 = 1.6;
/// A `gm_flame` this near a campfire's bed is its flame, and one this near a forge's bed is
/// in its hearth, whose smoke goes up the chimney, units.
const ITS_FLAME: f32 = 48.0;
const IN_HEARTH: f32 = 96.0;
/// A bed wider than this is a forge's.
const FORGE_SPREAD: f32 = 4.0;
/// A `gm_flame` this large is a beacon, an open fire on a tower's top that smokes in full as a
/// campfire of its size does (the land's dressing table: a beacon's flame is 2, the six
/// zones' 4; a brazier's 1 to 1.4, a torch's 1).
const BEACON: f32 = 2.0;
/// A brazier's, a torch's or a candle's smoke against a campfire's of its size: how high it
/// rises, how wide its puffs grow and how thick it is (G21's review: the Dungeon's door's
/// braziers stood in broad grey sheets across the wall behind them).
const COALS_SMOKE: (f32, f32, f32) = (0.45, 0.45, 0.5);
/// The smoke thins to nothing as the eye comes within this of a puff, units (10 m to 2 m),
/// so that it never covers what stands behind it.
const SMOKE_NEAR: (f32, f32) = (64.0, 320.0);

/// The flame's colours: the outer tongues at their foot and their tip, and the heart's. None
/// is white: an unlit colour blended over the frame never comes to more than itself, so a
/// fire cannot blow out to white by night (the land has no night yet; its `light` entities
/// are baked by no one on the land's ground).
const OUTER_FOOT: [f32; 3] = [1.0, 0.42, 0.06];
const OUTER_TIP: [f32; 3] = [1.0, 0.22, 0.02];
const HEART_FOOT: [f32; 3] = [1.0, 0.86, 0.46];
const HEART_TIP: [f32; 3] = [1.0, 0.56, 0.12];
/// The smoke's grey at its foot and where it thins out at the top.
const SMOKE_LOW: [f32; 3] = [0.52, 0.52, 0.52];
const SMOKE_HIGH: [f32; 3] = [0.84, 0.85, 0.87];
/// Which way a light wind takes the smoke (unit, level).
const WIND: Vec3 = Vec3::new(0.6, 0.8, 0.0);

fn ink(c: [f32; 3], a: f32) -> Rgba {
    [c[0], c[1], c[2], a]
}

/// How tall a flame of size `s` stands, units: a candle's 2.6 (8 cm), a torch's 10.5, a
/// brazier's 21, a campfire's 27 (0.84 m), a beacon's 42; past 2 by its size alone.
pub fn flame_height(s: f32) -> f32 {
    10.5 * s * s.min(2.0)
}

/// How high a campfire's smoke rises at size `s`, units (9.6 m at 1.6); a fire of coals
/// with no campfire's bed under it (a brazier, a torch, a candle) smokes `COALS_SMOKE` of it.
pub fn smoke_height(s: f32) -> f32 {
    120.0 * s * s.min(2.0)
}

/// How far a fire of size `s` is drawn, units: a candle's 44 m, a torch's 125 m, a
/// campfire's 250 m, a beacon's 350 m (its smoke is a dozen pixels there).
pub fn reach(s: f32) -> f32 {
    4000.0 * s.powf(1.5)
}

/// The fires of `beds` at `t` seconds, seen from `eye`.
pub fn fires(mesh: &mut FxMesh, beds: &[Bed], t: f32, eye: Vec3) {
    for (n, &(bed, yaw, spread, tall)) in beds.iter().enumerate() {
        let d = (bed - eye).length();
        let seed = n as f32 * 7.3;
        if d <= GLINTS_REACH {
            coals(mesh, (bed, yaw, spread, tall), t, eye, seed);
        }
        // A `gm_flame` burns at its size; a campfire's bed with none on it at a campfire's.
        // A forge's coals have no flame over them: theirs is the `gm_flame` in the hearth.
        let near = |x: f32, flames: bool| {
            beds.iter()
                .any(|b| (b.3 > 0.0) == flames && b.0 != bed && (b.0 - bed).length() < x)
        };
        let size = if tall > 0.0 {
            spread
        } else if spread <= FORGE_SPREAD && !near(ITS_FLAME, true) {
            CAMP
        } else {
            continue;
        };
        let far = reach(size);
        if d > far {
            continue;
        }
        let fade = 1.0 - smoothstep(0.75 * far, far, d);
        flame(mesh, bed, size, t, seed, eye, fade);
        let hearth = beds
            .iter()
            .any(|b| b.3 == 0.0 && b.2 > FORGE_SPREAD && (b.0 - bed).length() < IN_HEARTH);
        if !hearth {
            // A campfire (its bed, or a flame on one) and a beacon smoke in full, coals in a
            // bowl little.
            let camp = tall == 0.0 || near(ITS_FLAME, false) || size >= BEACON;
            smoke(mesh, (bed, size, camp), t, seed, eye, fade);
        }
    }
}

fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The coals' glow, flickering, and embers rising and dying as they go.
fn coals(mesh: &mut FxMesh, (bed, yaw, spread, tall): Bed, t: f32, eye: Vec3, seed: f32) {
    // A fire smaller than a campfire has smaller glints and embers that rise less, by its
    // size all the way down: a candle's flame (0.5) is a sixth of a campfire's (until
    // 2026-12-26 nothing went under a third, and a candle's flame and its embers stood
    // bigger than the candle, G4's report).
    let small = (spread / 3.0).clamp(0.05, 1.0);
    let facing = Vec3::new(yaw.cos(), yaw.sin(), 0.0);
    let across = Vec3::new(-yaw.sin(), yaw.cos(), 0.0);
    for k in 0..7 {
        let kf = k as f32;
        let flicker = 0.6 + 0.4 * (t * (5.0 + kf * 0.7) + kf * 1.9 + seed).sin();
        let at = bed
            + across * ((kf - 3.0) * spread)
            + facing * (((kf * 2.1 + seed).sin()) * spread * 1.3)
            + Vec3::Z * (tall * (3.0 - (kf - 3.0).abs()));
        mesh.glint(
            at,
            (7.0 + 5.0 * flicker) * small,
            eye,
            [1.0, 0.55 + 0.25 * flicker, 0.12, 0.55 * flicker],
        );
    }
    // Embers: each on its own loop up out of the mouth, drifting as it rises; a flame
    // smaller than a torch's throws none.
    for k in 0..if small < 0.3 { 0 } else { 6 } {
        let kf = k as f32;
        let phase = (t * 0.55 + kf * 0.17 + seed * 0.1).fract();
        let rise = 70.0 * phase * small;
        let sway = 6.0 * small * (t * 2.3 + kf * 2.7 + seed).sin();
        let at = bed
            + across * ((kf - 2.5) * spread * 0.8 + sway)
            + facing * (spread + 14.0 * phase)
            + Vec3::Z * (6.0 + rise);
        let life = (1.0 - phase).powi(2);
        // A glow round a hotter middle, both fading to nothing at their edges.
        // (Until 2026-12-25 a streak four units long and four across: a ribbon
        // ends square, and a short wide one is a pale tile in the air, C-4.)
        let r = (1.4 + 1.8 * life) * small.max(0.6);
        for (r, ink) in [
            (r * 1.8, [1.0, 0.45, 0.08, 0.5 * life]),
            (r * 0.8, [1.0, 0.85, 0.45, 0.95 * life]),
        ] {
            mesh.glint(at, r, eye, ink);
        }
    }
}

/// The outer tongues: where each stands across the flame (a share of its width), how tall it
/// is (of the flame's height) and how wide (of its width, either side).
const TONGUES: [(f32, f32, f32); 5] = [
    (-0.4, 0.6, 0.4),
    (-0.2, 0.85, 0.5),
    (0.0, 1.0, 0.6),
    (0.22, 0.8, 0.5),
    (0.42, 0.55, 0.4),
];

/// A flame of size `s` standing on `at`: five orange tongues licking and swaying, each a
/// kite facing the eye, widest a third of the way up, fading to nothing at its tip and
/// soft at its sides (they overlap into a body that is solid only in the middle), and a pale
/// heart of two.
fn flame(mesh: &mut FxMesh, at: Vec3, s: f32, t: f32, seed: f32, eye: Vec3, fade: f32) {
    let h = flame_height(s);
    let w = 0.32 * h;
    let right = (eye - at).cross(Vec3::Z).normalize_or(Vec3::Y);
    let tongue = |mesh: &mut FxMesh, k: f32, (x, tall, half): (f32, f32, f32), foot, tip| {
        let lick = 0.82
            + 0.18 * (t * (7.0 + 1.3 * k) + seed + k * 2.1).sin()
            + 0.06 * (t * 17.3 + k * 4.7 + seed).sin();
        let sway = 0.16 * h * (t * (2.3 + 0.4 * k) + seed * 1.7 + k * 1.9).sin();
        let base = at + right * (x * w);
        let high = h * tall * lick;
        let top = base + Vec3::Z * high + right * sway;
        let waist = base + Vec3::Z * (0.3 * high) + right * (0.25 * sway);
        let (side, foot, tip) = (right * (half * w), ink(foot, 0.95 * fade), ink(tip, 0.0));
        let foot_edge = [foot[0], foot[1], foot[2], 0.3 * foot[3]];
        mesh.tri((base, foot), (waist - side, foot_edge), (top, tip));
        mesh.tri((base, foot), (top, tip), (waist + side, foot_edge));
    };
    for (k, &shape) in TONGUES.iter().enumerate() {
        tongue(mesh, k as f32, shape, OUTER_FOOT, OUTER_TIP);
    }
    for k in 0..2 {
        let x = (k as f32 - 0.5) * 0.3;
        tongue(mesh, 5.0 + k as f32, (x, 0.65, 0.3), HEART_FOOT, HEART_TIP);
    }
}

/// The smoke of a fire of size `s` on `at`: puffs on a loop up a thread that leans with the
/// wind, each growing and thinning as it rises, coming in over its first fifth and gone at
/// the top, so that none appears or goes at once. Past 50 m its puffs grow by up to a half,
/// as smoke seen from afar is a broader haze, so that a thread is not lost under a pixel;
/// within 10 m of the eye a puff thins out, gone at 2 m.
fn smoke(
    mesh: &mut FxMesh,
    (at, s, camp): (Vec3, f32, bool),
    t: f32,
    seed: f32,
    eye: Vec3,
    fade: f32,
) {
    let (tall, wide, thick) = if camp { (1.0, 1.0, 1.0) } else { COALS_SMOKE };
    let h = flame_height(s);
    let high = smoke_height(s) * tall;
    let count = (4.0 + 7.0 * s).round().clamp(5.0, 26.0) as usize;
    let afar = 1.0 + 0.5 * smoothstep(GLINTS_REACH, 4.0 * GLINTS_REACH, (at - eye).length());
    let (r0, r1) = (0.3 * h * afar * wide, (0.16 * high + 0.3 * h) * afar * wide);
    // Thicker as more burns: a candle's a faint wisp, a campfire's a column.
    let strength = (0.1 + 0.3 * s).min(0.7) * s.min(1.0) * thick * fade;
    // It rises at about a metre a second (a candle's slower), whatever its height.
    let rate = (16.0 + 12.0 * s) / high;
    let right = (eye - at).cross(Vec3::Z).normalize_or(Vec3::Y);
    for k in 0..count {
        let kf = k as f32;
        let phase = (t * rate + kf / count as f32 + seed * 0.13).fract();
        let r = r0 + (r1 - r0) * phase.powf(0.8);
        let lean = WIND * (0.4 * high * phase * phase)
            + right * (0.5 * r * (t * 0.9 + kf * 1.7 + seed).sin());
        let p = at + Vec3::Z * (0.7 * h + high * phase) + lean;
        let near = smoothstep(SMOKE_NEAR.0, SMOKE_NEAR.1, (p - eye).length());
        let a = strength * near * (phase * 8.0).min(1.0) * (1.0 - phase);
        let grey = std::array::from_fn(|c| SMOKE_LOW[c] + (SMOKE_HIGH[c] - SMOKE_LOW[c]) * phase);
        puff(mesh, p, r, eye, ink(grey, a));
    }
}

/// A round soft puff at `at` of radius `r` facing `eye`: `colour` in the middle, nothing at
/// the rim.
fn puff(mesh: &mut FxMesh, at: Vec3, r: f32, eye: Vec3, colour: Rgba) {
    let to = (eye - at).normalize_or(Vec3::X);
    let right = to.cross(Vec3::Z).normalize_or(Vec3::Y) * r;
    let up = right.cross(to).normalize_or(Vec3::Z) * r;
    let rim = [colour[0], colour[1], colour[2], 0.0];
    const SIDES: usize = 8;
    let corner = |i: usize| {
        let (sin, cos) = (i as f32 / SIDES as f32 * std::f32::consts::TAU).sin_cos();
        at + right * cos + up * sin
    };
    for i in 0..SIDES {
        mesh.tri((at, colour), (corner(i), rim), (corner(i + 1), rim));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drawn(beds: &[Bed], eye: Vec3) -> usize {
        let mut mesh = FxMesh::default();
        fires(&mut mesh, beds, 3.7, eye);
        mesh.verts.len() / 3
    }

    #[test]
    fn a_fire_is_sized_by_what_burns() {
        // A candle's flame is a tenth of a campfire's, its smoke a tenth as high.
        assert!(flame_height(0.5) * 9.0 < flame_height(1.6));
        assert!(smoke_height(0.5) * 9.0 < smoke_height(1.6));
        assert!(flame_height(1.0) < flame_height(1.4) && flame_height(1.6) < flame_height(2.0));
        // A campfire's flame stands under a metre, its smoke eight to twelve.
        assert!((22.0..32.0).contains(&flame_height(1.6)));
        assert!((256.0..384.0).contains(&smoke_height(1.6)));
        // The arena's great brazier (3) is not a tower of fire.
        assert!(flame_height(3.0) < 96.0);
    }

    #[test]
    fn a_campfire_is_seen_at_150_m_and_a_candle_only_near() {
        let fire = |s: f32| (Vec3::ZERO, 0.0, s, 1.8 * s);
        let eye = |m: f32| Vec3::new(m * 32.0, 0.0, 56.0);
        // At 30 m and at 150 m a campfire draws its flame and its smoke; past its reach
        // nothing (its glints and embers end at 50 m).
        let at30 = drawn(&[fire(1.6)], eye(30.0));
        let at150 = drawn(&[fire(1.6)], eye(150.0));
        assert!(at150 > 7 + 8 * 5, "{at150}");
        assert!(at30 > at150, "{at30} {at150}");
        assert_eq!(drawn(&[fire(1.6)], eye(400.0)), 0);
        // A candle is drawn at 30 m and not at 150 m.
        assert!(drawn(&[fire(0.5)], eye(30.0)) > 0);
        assert_eq!(drawn(&[fire(0.5)], eye(150.0)), 0);
    }

    /// The alpha a mesh lays down, all told.
    fn ink_of(mesh: &FxMesh) -> f32 {
        mesh.verts.iter().map(|v| v.color[3]).sum()
    }

    #[test]
    fn a_brazier_smokes_less_than_a_campfire_and_smoke_thins_near_the_eye() {
        let smoked = |camp: bool, eye: Vec3| {
            let mut mesh = FxMesh::default();
            smoke(&mut mesh, (Vec3::ZERO, 2.0, camp), 3.7, 0.0, eye, 1.0);
            ink_of(&mesh)
        };
        let off = Vec3::new(640.0, 0.0, 200.0);
        assert!(smoked(false, off) < 0.6 * smoked(true, off));
        // From a metre beside its thread, next to nothing of it.
        let beside = Vec3::new(32.0, 0.0, 150.0);
        assert!(smoked(true, beside) < 0.25 * smoked(true, off));
    }

    /// G23: a beacon (a flame of 2) on a tower smokes as a campfire of its size, a brazier
    /// (1.4) as coals in a bowl.
    #[test]
    fn a_beacon_smokes_in_full_and_a_brazier_little() {
        let eye = Vec3::new(3000.0, 0.0, 200.0);
        // Past the glints' reach: a fire is its flame and its smoke.
        let drawn_as = |s: f32, camp: bool| {
            let mut mesh = FxMesh::default();
            flame(&mut mesh, Vec3::ZERO, s, 3.7, 0.0, eye, 1.0);
            smoke(&mut mesh, (Vec3::ZERO, s, camp), 3.7, 0.0, eye, 1.0);
            ink_of(&mesh)
        };
        let fire = |s: f32| {
            let mut mesh = FxMesh::default();
            fires(&mut mesh, &[(Vec3::ZERO, 0.0, s, 1.8 * s)], 3.7, eye);
            ink_of(&mesh)
        };
        assert_eq!(
            fire(2.0),
            drawn_as(2.0, true),
            "a beacon smokes as a campfire"
        );
        assert_eq!(
            fire(1.4),
            drawn_as(1.4, false),
            "a brazier as coals in a bowl"
        );
        assert!(drawn_as(2.0, true) > drawn_as(2.0, false));
    }

    #[test]
    fn a_campfire_s_bed_burns_once_and_a_forge_s_coals_do_not_smoke() {
        let eye = Vec3::new(3000.0, 0.0, 56.0);
        let bed = (Vec3::new(0.0, 0.0, 4.0), 0.0, 3.0, 0.0);
        let flame = (Vec3::ZERO, 0.0, 1.6, 2.88);
        // Past the glints' reach: the flame and the smoke alone. A campfire's bed with no
        // flame on it burns as one; with its flame on it, it adds nothing.
        let alone = drawn(&[bed], eye);
        let with_flame = drawn(&[flame], eye);
        assert!(alone > 0);
        assert_eq!(alone, with_flame);
        assert_eq!(drawn(&[bed, flame], eye), with_flame);
        // A forge's bed draws no flame; the flame in its hearth draws no smoke.
        let forge = (Vec3::new(40.0, 0.0, 20.0), 0.0, 9.0, 0.0);
        let hearth = (Vec3::new(0.0, 0.0, 24.0), 0.0, 1.4, 2.52);
        assert_eq!(drawn(&[forge], eye), 0);
        assert!(drawn(&[forge, hearth], eye) < drawn(&[hearth], eye));
    }
}
