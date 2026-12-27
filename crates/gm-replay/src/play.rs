//! Playing a replay back (ANTICHEAT.md 3.4): the bodies at any time between two frames,
//! interpolated the way a client interpolates other players.

use glam::Vec3;
use gm_net::client::{RenderEntity, lerp_angle};
use gm_net::quant;
use gm_net::snapshot::EntityState;

use crate::Replay;

/// A body `alpha` of the way from frame `a` to the next, `b`: its place and its angles glide
/// between the two, and the rest of it (its stance, its flags, its statuses, its health) is
/// `a`'s until the time is at `b`'s tick, as the client draws another body (FEEL.md 3.1:
/// a sample's state takes effect at its own tick). It was the nearer frame's until
/// 2026-12-24, half a tick early.
fn render(a: &EntityState, b: Option<&EntityState>, alpha: f32, dt: f32) -> RenderEntity {
    let pa = Vec3::from(quant::dequantize_pos3(a.pos));
    let (pos, yaw, pitch, vel) = match b {
        Some(b) => {
            let pb = Vec3::from(quant::dequantize_pos3(b.pos));
            (
                pa.lerp(pb, alpha),
                lerp_angle(quant::wire_to_yaw(a.yaw), quant::wire_to_yaw(b.yaw), alpha),
                quant::wire_to_pitch(a.pitch) * (1.0 - alpha)
                    + quant::wire_to_pitch(b.pitch) * alpha,
                (pb - pa) / dt,
            )
        }
        None => (
            pa,
            quant::wire_to_yaw(a.yaw),
            quant::wire_to_pitch(a.pitch),
            Vec3::ZERO,
        ),
    };
    RenderEntity {
        id: a.id,
        kind: a.spawn.kind(),
        spawn: a.spawn,
        pos,
        yaw,
        pitch,
        anim: a.anim,
        acting: 0,
        flags: a.flags,
        status: a.status,
        health: a.health,
        vel,
    }
}

impl Replay {
    /// The index of the frame at or before `seconds` from the start, and how far into the
    /// step to the next one that is (0..1).
    pub fn locate(&self, seconds: f32) -> (usize, f32) {
        let hz = self.header.hz.max(1) as f32;
        let at = (seconds.max(0.0) * hz).min(self.frames.len().saturating_sub(1) as f32);
        // Frames are one tick apart; a file is never sparse.
        (at.floor() as usize, at.fract())
    }

    /// Every entity at `seconds` from the start.
    pub fn entities_at(&self, seconds: f32) -> Vec<RenderEntity> {
        let (i, alpha) = self.locate(seconds);
        let Some(a) = self.frames.get(i) else {
            return Vec::new();
        };
        let b = self.frames.get(i + 1);
        let dt = 1.0 / self.header.hz.max(1) as f32;
        a.snapshot
            .entities
            .iter()
            .map(|ea| {
                let eb = b.and_then(|b| b.snapshot.find(ea.id));
                render(ea, eb, alpha, dt)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use gm_core::sim::anim;
    use gm_net::snapshot::{EntityState, Snapshot, SpawnInfo, flags};

    use super::*;
    use crate::{Frame, Header, Reason};

    /// A body's record at `x`, in `stance`, crouched or not.
    fn body(x: f32, stance: u8, crouched: bool) -> EntityState {
        EntityState {
            id: 7,
            spawn: SpawnInfo::Player {
                frame: 1,
                team: 1,
                aspects: 0,
            },
            pos: quant::quantize_pos3([x, 0.0, 24.0]),
            yaw: quant::yaw_to_wire(0.0),
            pitch: quant::pitch_to_wire(0.0),
            vel: None,
            anim: stance,
            acting: 0,
            health: Some(if crouched { 40 } else { 50 }),
            flags: flags::ALIVE | if crouched { flags::CROUCHED } else { 0 },
            status: 0,
        }
    }

    /// FEEL.md 3.1, as the client draws another body (`ClientState::others_at`): between two
    /// frames the place glides, and the rest (the stance, the flags, the health) is the
    /// earlier frame's until the time is at the later one's tick. The viewer took the nearer
    /// of the two until 2026-12-24, half a tick early.
    #[test]
    fn a_frame_s_state_takes_effect_at_its_own_tick() {
        let frame = |tick: u32, e: EntityState| {
            let mut snapshot = Snapshot::new(tick);
            snapshot.entities = vec![e];
            Frame {
                tick,
                snapshot,
                events: Vec::new(),
            }
        };
        let replay = Replay {
            header: Header {
                version: crate::REPLAY_VERSION,
                codec: crate::SNAPSHOT_CODEC,
                content_hash: 0,
                teams: false,
                zone: "test".into(),
                map: "arena".into(),
                map_hash: 0,
                hz: 64,
                pace: 1.0,
                first_tick: 10,
                started_unix: 0,
                reason: Reason::Fight,
                reports: Vec::new(),
                roster: Vec::new(),
            },
            frames: vec![
                frame(10, body(0.0, anim::WINDUP, false)),
                frame(11, body(64.0, anim::SWING, true)),
            ],
        };
        for alpha in [0.0, 0.25, 0.5, 0.75, 0.99] {
            let e = replay.entities_at(alpha / 64.0)[0];
            let state = (e.anim, e.flags & flags::CROUCHED, e.health);
            assert_eq!(state, (anim::WINDUP, 0, Some(50)), "at {alpha}");
            assert!((e.pos.x - 64.0 * alpha).abs() < 0.3, "glides: {}", e.pos.x);
        }
        let e = replay.entities_at(1.0 / 64.0)[0];
        let state = (e.anim, e.flags & flags::CROUCHED, e.health);
        assert_eq!(state, (anim::SWING, flags::CROUCHED, Some(40)));
    }
}
