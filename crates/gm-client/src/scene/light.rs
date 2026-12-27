//! A scene's light (docs/SCENES.md 6): the four effects a row can ask for (`glow`, `sparks`,
//! `fires`, `flash`), drawn with the public calls of [`FxMesh`] and nothing else. The row
//! says when, where, how large, how long and in what colour; an effect's inner shape (the
//! nine licks of a fire, a thread's arc and sway, a flash's growth and the ring at the
//! feet) is here, as the rite's act had it: with the rite's row these functions draw what
//! the rite's act drew (`act.rs` of main a45ea720).

use glam::Vec3;
use gm_core::scene::{Fx, FxKind, Ink};

use crate::fx::FxMesh;

/// Of a build that holds no element: candle light.
pub(crate) const CANDLE: [f32; 3] = [1.0, 0.86, 0.62];
const GOLD: [f32; 3] = [1.0, 0.78, 0.30];
const PALE: [f32; 3] = [0.86, 0.92, 1.0];

/// The map's flames this near the place of a `fires` effect are its fires.
pub(crate) const FIRES_NEAR: f32 = 160.0;
/// Without one, two candles stand this far to each side of it, this high over it.
const CANDLES: f32 = 12.0;
const CANDLES_HIGH: f32 = 8.0;

/// The sizes the inner shapes were made at (the rite's): a glow of 15, a flash of 22.
const GLOW: f32 = 15.0;
const FLASH: f32 = 22.0;

/// The colour a row's ink is for a scene whose opener's first element is `element` (the
/// zone's word; 255 or anything that is no element: none), and whose starter handed it
/// the colour `given` with its thing.
pub(crate) fn colour(ink: Ink, element: u8, given: Option<[f32; 3]>) -> [f32; 3] {
    match ink {
        Ink::Element => crate::avatars::ASPECT_COLOURS
            .get(element as usize)
            .copied()
            .unwrap_or(CANDLE),
        Ink::Gold => GOLD,
        Ink::Pale => PALE,
        Ink::Given => given.unwrap_or(GOLD),
        Ink::Rgb(c) => c,
    }
}

/// From 0 to 1, slow at both ends.
fn ease(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// How whole an effect is `since` seconds after its beat, 0 to 1: it comes over its
/// `rise`, stands, and has gone over its `fall` when its `secs` are up.
pub(crate) fn whole(fx: &Fx, since: f32) -> f32 {
    if since < 0.0 {
        return 0.0;
    }
    ease(since / fx.rise.max(0.01)) * ease((fx.secs - since) / fx.fall.max(0.01))
}

/// The fires of a `fires` effect at `at`: the map's flames near it, and where it has none
/// two candles on it, one to each side (`across`: the anchor's left).
pub(crate) fn fires(at: Vec3, across: Vec3, flames: impl Iterator<Item = Vec3>) -> Vec<Vec3> {
    let near: Vec<Vec3> = flames
        .filter(|fire| (*fire - at).length() <= FIRES_NEAR)
        .collect();
    if !near.is_empty() {
        return near;
    }
    let across = across.normalize_or(Vec3::Y) * CANDLES;
    [-across, across]
        .map(|to| at + to + Vec3::Z * CANDLES_HIGH)
        .to_vec()
}

/// Where an effect is in the world this frame.
pub(crate) struct Lit<'a> {
    /// Where it stands, or comes from.
    pub at: Vec3,
    /// Where `sparks` go.
    pub to: Vec3,
    /// The floor under the body in whose hands a `flash` is: its ring lies there.
    pub feet: Option<Vec3>,
    /// The fires of a `fires` effect ([`fires`]).
    pub fires: &'a [Vec3],
    pub ink: [f32; 3],
    /// The scene's own time (the licks of a fire go by it) and the frame's eye.
    pub t: f32,
    pub eye: Vec3,
}

/// One effect of a row, `since` seconds after its beat.
pub(crate) fn draw(mesh: &mut FxMesh, fx: &Fx, since: f32, lit: &Lit<'_>) {
    if since < 0.0 {
        return;
    }
    match fx.kind {
        FxKind::Glow => glow(mesh, fx, since, lit),
        FxKind::Sparks => sparks(mesh, fx, since, lit),
        FxKind::Fires => flames(mesh, fx, since, lit),
        FxKind::Flash => flash(mesh, fx, since, lit),
    }
}

fn of(ink: [f32; 3], a: f32) -> [f32; 4] {
    [ink[0], ink[1], ink[2], a]
}

/// The ink, paler: the heart of a light.
fn pale(ink: [f32; 3], a: f32) -> [f32; 4] {
    let c = ink.map(|c| c + (1.0 - c) * 0.4);
    [c[0], c[1], c[2], a]
}

/// The fires rise in the ink: nine licks a fire, `size` high when they are whole.
fn flames(mesh: &mut FxMesh, fx: &Fx, since: f32, lit: &Lit<'_>) {
    let up = whole(fx, since);
    if up <= 0.01 {
        return;
    }
    let t = lit.t;
    for (n, fire) in lit.fires.iter().enumerate() {
        for k in 0..9 {
            let kf = k as f32 / 8.0;
            let lick = 0.75 + 0.25 * (t * (9.0 + 2.0 * kf) + kf * 5.0 + n as f32 * 2.1).sin();
            let sway = 2.5 * kf * (t * 6.0 + kf * 4.0 + n as f32).sin();
            let at = *fire + Vec3::new(sway, sway * 0.6, 4.0 + fx.size * kf * up);
            mesh.glint(
                at,
                (13.0 - 8.5 * kf) * (0.5 + up) * lick,
                lit.eye,
                of(lit.ink, 0.6 * up * (1.0 - 0.6 * kf)),
            );
        }
    }
}

/// A light that stands up out of its place, brighter at its foot: `size` across.
fn glow(mesh: &mut FxMesh, fx: &Fx, since: f32, lit: &Lit<'_>) {
    let up = whole(fx, since);
    if up <= 0.01 {
        return;
    }
    let by = fx.size / GLOW;
    for (r, high, a) in [(7.0, 120.0, 0.34), (15.0, 78.0, 0.2)] {
        mesh.wall(
            lit.at,
            r * by * (0.6 + 0.4 * up),
            high * by * up,
            of(lit.ink, a * up),
            of(lit.ink, 0.0),
        );
    }
    let heart = lit.at + Vec3::Z * 14.0 * by;
    mesh.glint(heart, 34.0 * by * up, lit.eye, pale(lit.ink, 0.55 * up));
}

/// When thread `k` of an effect's `count` sets out, in seconds after the beat: the first
/// at once, the last so that it has arrived when the effect's `secs` are up.
pub(crate) fn sets_out(fx: &Fx, k: u8) -> f32 {
    let gaps = f32::from(fx.count.max(2) - 1);
    (fx.secs - fx.each).max(0.0) / gaps * f32::from(k)
}

/// Threads of light from a place to a place, one after another, high in the middle of the
/// way, each with a point of light at its head.
fn sparks(mesh: &mut FxMesh, fx: &Fx, since: f32, lit: &Lit<'_>) {
    let (from, to) = (lit.at, lit.to);
    let line = (to - from).normalize_or(Vec3::X);
    let aside = line.cross(Vec3::Z).normalize_or_zero();
    for k in 0..fx.count {
        let kf = f32::from(k);
        let on = (since - sets_out(fx, k)) / fx.each.max(0.01);
        if !(0.0..1.0).contains(&on) {
            continue;
        }
        let way = |x: f32| {
            let bow = (x * std::f32::consts::PI).sin();
            let side = (kf * 2.4).sin() * 16.0 * bow;
            let over = 30.0 * bow * (0.7 + 0.3 * (kf * 1.7).cos());
            from.lerp(to, x) + Vec3::Z * over + aside * side
        };
        let x = ease(on);
        let a = (on * 6.0).min(1.0) * ((1.0 - on) * 5.0).min(1.0);
        let head = way(x);
        mesh.streak(
            way((x - 0.15).max(0.0)),
            head,
            0.8,
            lit.eye,
            of(lit.ink, 0.0),
            of(lit.ink, 0.8 * a),
        );
        mesh.glint(head, 3.4, lit.eye, pale(lit.ink, 0.95 * a));
    }
}

/// A round flash that goes at once; in a body's hands, a ring on the floor at its feet
/// as well.
fn flash(mesh: &mut FxMesh, fx: &Fx, since: f32, lit: &Lit<'_>) {
    let secs = fx.secs.max(0.01);
    if since >= secs {
        return;
    }
    let gone = 1.0 - since / secs;
    let by = fx.size / FLASH;
    // (Round: a glint is a diamond, and as large as this one sees it.)
    let facing = lit.eye - lit.at;
    mesh.disc(
        lit.at,
        facing,
        fx.size + 2.0 * fx.size * since,
        pale(lit.ink, 0.8 * gone * gone),
    );
    if let Some(feet) = lit.feet {
        mesh.disc(
            feet + Vec3::Z * 0.5,
            Vec3::Z,
            (24.0 + 90.0 * since) * by,
            of(lit.ink, 0.5 * gone * gone),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The rite's fires as its row has them (docs/SCENES.md 3.5).
    fn rite_fires() -> Fx {
        Fx {
            kind: FxKind::Fires,
            size: 46.0,
            secs: 3.1,
            rise: 0.85,
            fall: 0.7,
            ..Fx::default()
        }
    }

    /// What `act::risen` was: up while he kneels, whole as the name comes (1.1), down
    /// with the act (3.0); the beat is at 0.25.
    fn risen(t: f32) -> f32 {
        ease((t - 0.25) / (1.1 - 0.25)) * ease((3.0 + 0.35 - t) / 0.7)
    }

    #[test]
    fn the_rite_s_fires_stand_as_high_as_the_act_s_did() {
        let fx = rite_fires();
        for step in 0..=300 {
            let t = step as f32 * 0.01;
            let (now, then) = (whole(&fx, t - 0.25), risen(t));
            assert!((now - then).abs() < 1e-4, "at {t}: {now} and {then}");
        }
        assert!(whole(&fx, -0.1) == 0.0 && whole(&fx, 1.1 - 0.25) > 0.95);
        assert!(whole(&fx, 3.0 - 0.25) < 0.6);
    }

    #[test]
    fn the_threads_leave_one_after_another_and_the_last_has_arrived_at_the_end() {
        // The rite's: 22 threads from 0.30, each 0.87 s, over 1.9 s.
        let fx = Fx {
            kind: FxKind::Sparks,
            count: 22,
            each: 0.87,
            secs: 1.9,
            ..Fx::default()
        };
        assert_eq!(sets_out(&fx, 0), 0.0);
        assert!((sets_out(&fx, 21) + fx.each - fx.secs).abs() < 1e-4);
        // (The act's left 47.8 ms apart: 0.055 s of a clock that ran 1.15 times as fast.)
        let apart = sets_out(&fx, 1) - sets_out(&fx, 0);
        assert!((apart - 0.055 / 1.15).abs() < 0.002, "{apart}");
        // One thread alone is no division by nothing.
        let one = Fx { count: 1, ..fx };
        assert_eq!(sets_out(&one, 0), 0.0);
    }

    #[test]
    fn an_altar_s_fires_are_the_map_s_beside_it_and_else_two_candles_on_it() {
        let stone = Vec3::new(0.0, 40.0, 44.0);
        let far = Vec3::new(900.0, 0.0, 50.0);
        let beside = Vec3::new(56.0, 40.0, 56.0);
        assert_eq!(fires(stone, Vec3::X, [far, beside].into_iter()), [beside]);
        let candles = fires(stone, Vec3::X, [far].into_iter());
        assert_eq!(candles[0].x, -candles[1].x);
        assert!((candles[0] - stone).length() < 20.0);
        assert_eq!(candles[0].z, 52.0);
    }

    #[test]
    fn every_effect_draws_while_it_lasts_and_nothing_before_or_after() {
        let lit = |fires: &'static [Vec3]| Lit {
            at: Vec3::new(0.0, 0.0, 40.0),
            to: Vec3::new(60.0, 0.0, 26.0),
            feet: Some(Vec3::new(60.0, 0.0, 0.0)),
            fires,
            ink: GOLD,
            t: 1.0,
            eye: Vec3::new(100.0, 100.0, 60.0),
        };
        static FIRE: [Vec3; 1] = [Vec3::new(10.0, 0.0, 50.0)];
        for kind in [FxKind::Glow, FxKind::Sparks, FxKind::Fires, FxKind::Flash] {
            let fx = Fx {
                kind,
                size: 20.0,
                secs: 1.0,
                rise: 0.15,
                fall: 0.15,
                count: 8,
                each: 0.5,
                ..Fx::default()
            };
            let drawn = |since: f32| {
                let mut mesh = FxMesh::default();
                draw(&mut mesh, &fx, since, &lit(&FIRE));
                mesh.verts.len()
            };
            assert_eq!(drawn(-0.1), 0, "{kind:?} before its beat");
            assert!(drawn(0.5) > 0, "{kind:?} in the middle");
            assert_eq!(drawn(1.05), 0, "{kind:?} after its seconds");
        }
    }

    #[test]
    fn an_ink_is_the_opener_s_element_or_candle_light() {
        let blue = crate::avatars::ASPECT_COLOURS[1];
        assert_eq!(colour(Ink::Element, 1, None), blue);
        assert_eq!(colour(Ink::Element, 255, None), CANDLE);
        assert_eq!(colour(Ink::Rgb([0.1, 0.2, 0.3]), 0, None), [0.1, 0.2, 0.3]);
        assert_ne!(colour(Ink::Gold, 0, None), colour(Ink::Pale, 0, None));
        // A key's own colour, handed with it; gold without.
        assert_eq!(
            colour(Ink::Given, 0, Some([0.86, 0.16, 0.12])),
            [0.86, 0.16, 0.12]
        );
        assert_eq!(colour(Ink::Given, 0, None), GOLD);
    }
}
