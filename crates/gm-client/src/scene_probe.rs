//! SCN-0's throwaway probe (never merged): about the code a scene's player adds to a browser
//! build, to measure its bytes. A table of scenes decoded from bytes, a timeline of beats
//! evaluated at a time, an eye chosen among stands with traces, marks turned by an anchor,
//! parts turned on hinges, and what it draws through the effects' mesh.

use bitcode::{Decode, Encode};
use glam::{Mat4, Quat, Vec3};
use gm_core::trace::{CollisionWorld, Hull};

use crate::fx::FxMesh;

#[derive(Clone, Debug, Decode, Encode)]
pub(crate) struct Mark {
    pub at: [f32; 3],
    pub yaw: f32,
    pub pose: u8,
    pub squad: [[f32; 2]; 3],
}

#[derive(Clone, Debug, Decode, Encode)]
pub(crate) enum Beat {
    Dark { secs: f32 },
    Bars { on: bool },
    Pose { who: u8, pose: u8, clip: u16 },
    Face { who: u8, at: u8 },
    Part { part: u8, to: f32, secs: f32, ease: u8 },
    Thing { model: u16, from: u8, to: u8, arc: f32, secs: f32, spin: f32 },
    Glow { at: u8, ink: u8, size: f32, secs: f32 },
    Sparks { from: u8, to: u8, ink: u8, count: u8, secs: f32 },
    Cue { cue: u8, at: u8 },
    Shot { stand: u8, at: u8, off: f32, draw_in: f32, zoom: [f32; 2], secs: f32 },
    Cut { stand: u8 },
    Words { key: u16, style: u8, secs: f32 },
    State { state: u8 },
    Gift,
}

#[derive(Clone, Debug, Decode, Encode)]
pub(crate) struct Scene {
    pub key: String,
    pub lasts: f32,
    pub marks: Vec<Mark>,
    pub stands: Vec<[f32; 2]>,
    pub points: Vec<[f32; 3]>,
    pub beats: Vec<(f32, Beat)>,
}

pub(crate) fn decode(bytes: &[u8]) -> Vec<Scene> {
    bitcode::decode(bytes).unwrap_or_default()
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Frame {
    pub eye: Option<(Vec3, f32, f32, f32)>,
    pub poses: Vec<(u8, u8, u16, f32)>,
    pub parts: Vec<(u8, Mat4)>,
    pub veil: f32,
    pub bars: f32,
    pub words: Option<(u16, u8, f32)>,
    pub cues: Vec<(u8, Vec3)>,
    pub state: Option<u8>,
}

fn ease(kind: u8, x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    match kind {
        1 => x * x * (3.0 - 2.0 * x),
        2 => 1.0 - (1.0 - x) * (1.0 - x),
        3 => {
            let k = 1.70158;
            1.0 + (k + 1.0) * (x - 1.0).powi(3) + k * (x - 1.0).powi(2)
        }
        _ => x,
    }
}

pub(crate) struct Anchor {
    pub at: Vec3,
    pub yaw: f32,
    pub scale: f32,
}

impl Anchor {
    fn place(&self, p: [f32; 3]) -> Vec3 {
        let turn = Quat::from_rotation_z(self.yaw.to_radians());
        self.at + turn * (Vec3::from(p) * self.scale)
    }
}

fn point(scene: &Scene, anchor: &Anchor, cast: &[Vec3], n: u8) -> Vec3 {
    match n {
        0..=31 => cast.get(n as usize).copied().unwrap_or(anchor.at),
        _ => scene
            .points
            .get(n as usize - 32)
            .map_or(anchor.at, |p| anchor.place(*p)),
    }
}

fn stand(
    world: &dyn CollisionWorld,
    scene: &Scene,
    anchor: &Anchor,
    cast: &[Vec3],
    (first, at, off): (u8, Vec3, f32),
) -> Option<Vec3> {
    let clear = |from: Vec3, to: Vec3| {
        let tr = world.trace(Hull::Point, from, to);
        !tr.start_solid && tr.fraction >= 0.96
    };
    let hidden = |eye: Vec3| {
        let line = at - eye;
        cast.iter().any(|b| {
            let t = ((*b - eye).dot(line) / line.length_squared().max(1.0)).clamp(0.0, 1.0);
            (eye + line * t - *b).length() < 26.0 && t < 0.85
        })
    };
    let n = scene.stands.len().max(1);
    (0..n)
        .map(|k| scene.stands[(first as usize + k) % n])
        .filter_map(|[turn, high]| {
            let dir = Quat::from_rotation_z((anchor.yaw + turn).to_radians()) * Vec3::X;
            let mut eye = at + dir * off;
            eye.z = anchor.at.z + high;
            let tr = world.trace(Hull::Point, at, eye);
            let whole = (eye - at).length();
            let free = (whole * tr.fraction - 10.0 * f32::from(tr.fraction < 1.0)).max(0.0);
            let eye = at + (eye - at) * (free / whole.max(1.0));
            (free >= 70.0 && clear(eye, at) && !hidden(eye)).then_some(eye)
        })
        .next()
}

pub(crate) fn frame(
    world: &dyn CollisionWorld,
    scene: &Scene,
    anchor: &Anchor,
    cast: &[Vec3],
    t: f32,
    fx: &mut FxMesh,
) -> Frame {
    let mut out = Frame::default();
    let mut shot: Option<(f32, u8, u8, f32, f32, [f32; 2], f32)> = None;
    for (start, beat) in &scene.beats {
        let since = t - *start;
        if since < 0.0 {
            continue;
        }
        match *beat {
            Beat::Dark { secs } => out.veil = out.veil.max(1.0 - (since / secs.max(0.01) - 1.0).abs()),
            Beat::Bars { on } => out.bars = if on { ease(1, since / 0.35) } else { 1.0 - ease(1, since / 0.35) },
            Beat::Pose { who, pose, clip } => {
                out.poses.retain(|p| p.0 != who);
                out.poses.push((who, pose, clip, since));
            }
            Beat::Face { .. } => {}
            Beat::Part { part, to, secs, ease: kind } => {
                let angle = to * ease(kind, since / secs.max(0.01));
                out.parts.retain(|p| p.0 != part);
                let m = Mat4::from_translation(anchor.at)
                    * Mat4::from_rotation_z(anchor.yaw.to_radians())
                    * Mat4::from_rotation_y(-angle.to_radians())
                    * Mat4::from_scale(Vec3::splat(anchor.scale));
                out.parts.push((part, m));
            }
            Beat::Thing { from, to, arc, secs, spin, .. } if since <= secs => {
                let x = ease(1, since / secs.max(0.01));
                let (a, b) = (point(scene, anchor, cast, from), point(scene, anchor, cast, to));
                let at = a.lerp(b, x) + Vec3::Z * arc * (x * std::f32::consts::PI).sin();
                let m = Mat4::from_translation(at) * Mat4::from_rotation_z(spin * since);
                out.parts.push((255, m));
            }
            Beat::Glow { at, ink, size, secs } if since <= secs => {
                let at = point(scene, anchor, cast, at);
                let a = (since * 6.0).min(1.0) * ((secs - since) * 3.0).min(1.0);
                let c = crate::avatars::ASPECT_COLOURS[ink as usize % 6];
                fx.wall(at, size * 0.4, size * 3.0 * a, [c[0], c[1], c[2], 0.3 * a], [c[0], c[1], c[2], 0.0]);
                fx.glint(at, size * a, anchor.at, [c[0], c[1], c[2], 0.6 * a]);
            }
            Beat::Sparks { from, to, ink, count, secs } if since <= secs => {
                let (a, b) = (point(scene, anchor, cast, from), point(scene, anchor, cast, to));
                let c = crate::avatars::ASPECT_COLOURS[ink as usize % 6];
                for k in 0..count {
                    let kf = k as f32;
                    let on = since / secs.max(0.01) * 1.4 - kf * 0.05;
                    if !(0.0..1.0).contains(&on) {
                        continue;
                    }
                    let way = |x: f32| {
                        let over = 30.0 * (x * std::f32::consts::PI).sin() * (0.7 + 0.3 * (kf * 1.7).cos());
                        let side = (kf * 2.4).sin() * 16.0 * (x * std::f32::consts::PI).sin();
                        a.lerp(b, x) + Vec3::Z * over + (b - a).cross(Vec3::Z).normalize_or_zero() * side
                    };
                    let x = ease(1, on);
                    fx.streak(way((x - 0.15).max(0.0)), way(x), 0.8, anchor.at, [c[0], c[1], c[2], 0.0], [c[0], c[1], c[2], 0.8]);
                    fx.glint(way(x), 3.4, anchor.at, [1.0, 1.0, 1.0, 0.9]);
                }
            }
            Beat::Cue { cue, at } if since < 0.05 => out.cues.push((cue, point(scene, anchor, cast, at))),
            Beat::Shot { stand, at, off, draw_in, zoom, secs } => shot = Some((*start, stand, at, off, draw_in, zoom, secs)),
            Beat::Cut { stand } => {
                if let Some(s) = &mut shot {
                    s.1 = stand;
                }
            }
            Beat::Words { key, style, secs } if since <= secs => out.words = Some((key, style, ease(1, since / 0.3))),
            Beat::State { state } => out.state = Some(state),
            _ => {}
        }
    }
    if let Some((start, first, at, off, draw_in, zoom, secs)) = shot {
        let at = point(scene, anchor, cast, at);
        if let Some(eye) = stand(world, scene, anchor, cast, (first, at, off)) {
            let x = ease(1, (t - start) / secs.max(0.01));
            let eye = eye.lerp(at + (eye - at) * draw_in, x);
            let d = (at - eye).normalize_or(Vec3::X);
            let lens = zoom[0] + (zoom[1] - zoom[0]) * x;
            out.eye = Some((eye, d.y.atan2(d.x).to_degrees(), -d.z.asin().to_degrees(), lens));
        }
    }
    out
}

/// The cast on its marks: each mark turned by the anchor, a squad behind its commander.
pub(crate) fn marks(scene: &Scene, anchor: &Anchor, cast: usize, squads: &[u8]) -> Vec<(Vec3, f32)> {
    let mut out = Vec::new();
    for (n, mark) in scene.marks.iter().take(cast).enumerate() {
        let at = anchor.place(mark.at);
        let yaw = anchor.yaw + mark.yaw;
        out.push((at, yaw));
        let turn = Quat::from_rotation_z(yaw.to_radians());
        for off in mark.squad.iter().take(squads.get(n).copied().unwrap_or(0) as usize) {
            out.push((at + turn * Vec3::new(off[0], off[1], 0.0), yaw));
        }
    }
    out
}
