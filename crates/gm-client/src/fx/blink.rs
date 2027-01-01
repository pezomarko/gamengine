//! A body that puts itself elsewhere at once (VOCABULARY.md 5.5, `blink`; LOOK.md 13.14): the
//! ability's `release`, made both where it left (its layers at `impact`: `reach` is how far it
//! went and the facing the way it went) and on the body where it is now, which it goes with.
//!
//! What tells it is the jump of the body as drawn: the word of the ability comes a frame before
//! or after it, and the picture slides over the ground between two ticks in a frame or two.

use std::collections::HashMap;

use glam::Vec3;
use gm_model::fx::{Beat, Row};

use super::recipes::{AREA, Ctx, Maker, Of, Place};
use super::{Effects, Fighter};

/// Faster than this, in units a second, a body is not moving but put elsewhere, by a frame no
/// longer than `FRAME` (where few frames are drawn the picture slides over a jump more slowly,
/// and what shows is told of besides); and how long the word and the jump wait for each other.
const PUT: f32 = 1600.0;
const FRAME: f32 = 1.0 / 30.0;
const WAITS: f32 = 0.2;

/// What a frame remembers of a body for it: where it was drawn, the jump under way or just
/// over (from where, for how long, whether it is over) and the ability told of it.
#[derive(Clone, Copy, Default)]
struct Track {
    feet: Vec3,
    frame: u64,
    jump: Option<(Vec3, f32, bool)>,
    told: Option<(Of, f32)>,
}

#[derive(Default)]
pub struct Blinks(HashMap<u32, Track>);

impl Effects {
    /// The body `key` acts `of`, which puts it elsewhere (nothing for any other ability). The
    /// own body's is told by its prediction, another's by the frame that samples its cast.
    pub fn blinks(&mut self, key: u32, of: Of) {
        if self.book.blinks(of) {
            self.blinked.0.entry(key).or_default().told = Some((of, 0.0));
        }
    }

    /// The body `f` as drawn this frame: its jump, and the two ends of it once it is over.
    pub(super) fn leapt(&mut self, f: &Fighter) {
        let (frame, dt) = (self.frame, self.dt);
        let track = self.blinked.0.entry(f.key).or_default();
        let went = if track.frame + 1 == frame {
            (f.feet - track.feet).length()
        } else {
            0.0
        };
        let from = std::mem::replace(&mut track.feet, f.feet);
        track.frame = frame;
        let fast = went > PUT * dt.min(FRAME) && went > 8.0;
        track.jump = match track.jump {
            Some((at, _, false)) if fast => Some((at, 0.0, false)),
            _ if fast => Some((from, 0.0, false)),
            Some((at, age, _)) if age + dt < WAITS => Some((at, age + dt, true)),
            _ => None,
        };
        let Some((of, age)) = track.told else { return };
        track.told = Some((of, age + dt));
        let left = match track.jump {
            Some((at, _, true)) => at,
            // (It went nowhere: a wall before its face.)
            None if age >= WAITS => f.feet,
            _ => return,
        };
        (track.told, track.jump) = (None, None);
        let way = f.feet - left;
        let ctx = Ctx {
            side: f.side,
            harmful: false,
            damage: None,
        };
        let row = Row {
            reach: way.length(),
            radius: way.length(),
            ..Row::default()
        };
        let leaves = Place {
            at: left,
            yaw: way.y.atan2(way.x).to_degrees(),
            ..Place::default()
        };
        let comes = Place {
            body: true,
            feet: f.feet,
            chest: f.chest,
            yaw: f.yaw,
            ..Place::default()
        };
        let maker = Maker::Verb(AREA);
        self.moment(Beat::Release, of, maker, leaves, row, ctx, None);
        let made = self.moments[2].len();
        self.moment(Beat::Release, of, maker, comes, row, ctx, None);
        for m in &mut self.moments[2][made..] {
            m.with = Some(f.key);
        }
    }

    /// What was not drawn in the frame that ends is forgotten.
    pub(super) fn blinks_end(&mut self) {
        let frame = self.frame;
        self.blinked.0.retain(|_, t| t.frame == frame);
    }

    /// Where the chest of the body `key` is, as last drawn: where a `link` of its blow begins.
    pub(super) fn chest(&self, key: u32) -> Option<Vec3> {
        let seen = self.seen.get(&key)?;
        Some(self.blinked.0.get(&key)?.feet + Vec3::Z * seen.chest)
    }
}

#[cfg(test)]
mod tests {
    use gm_core::sim::anim;
    use gm_core::tick::TickRate;

    use super::super::recipes::shipped_manifest;
    use super::super::{FxMesh, FxVertex, Side};
    use super::*;

    const EYE: Vec3 = Vec3::new(-300.0, -200.0, 200.0);
    const KEY: u32 = 7;

    fn client() -> (Effects, gm_core::build::ContentPack) {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
        let pack =
            gm_content::load_dir(std::path::Path::new(dir), TickRate::TOWN).expect("content");
        let mut fx = Effects::default();
        fx.know(Some(&shipped_manifest()), Some(&pack));
        (fx, pack)
    }

    /// A frame of the body at `feet`; `more` is done before it is told of.
    fn frame(
        fx: &mut Effects,
        dt: f32,
        feet: Vec3,
        more: impl FnOnce(&mut Effects),
    ) -> Vec<FxVertex> {
        let mut mesh = FxMesh::default();
        fx.begin(dt);
        more(fx);
        let body = Fighter {
            key: KEY,
            feet,
            chest: 32.0,
            yaw: 0.0,
            anim: anim::IDLE,
            swing: None,
            side: Side::Own,
            health: Some(90),
        };
        fx.fighter(&body, &mut mesh);
        fx.draw(EYE, &mut mesh);
        fx.end();
        mesh.verts
    }

    /// The two ends of a blink are drawn at once, whichever of the word and the jump comes
    /// first and however many frames the picture slides over it; a body that is merely put
    /// elsewhere (a correction, a gate) shows nothing, nor does an ability that is no blink.
    #[test]
    fn a_blink_shows_where_it_left_and_where_it_came() {
        let there = Vec3::new(0.0, 256.0, 0.0);
        let (fast, slow) = (1.0 / 60.0, 0.1);
        for (told, slides, dt) in [
            (1, 1, fast),
            (2, 1, fast),
            (1, 3, fast),
            (4, 2, fast),
            (1, 2, slow),
        ] {
            let (mut fx, pack) = client();
            let of = Of::acting(pack.find("blink").expect("the row") + 1);
            let mut both = false;
            for n in 0..80 {
                let share = (n as f32 / slides as f32).min(1.0);
                let word = |fx: &mut Effects| {
                    if n == told {
                        fx.blinks(KEY, of);
                    }
                };
                let verts = frame(&mut fx, dt, there * share, word);
                let near = |p: Vec3| {
                    let close = |v: &&FxVertex| (Vec3::from(v.pos) - p).truncate().length() < 40.0;
                    verts.iter().filter(close).count()
                };
                both |= near(Vec3::ZERO) > 60 && near(there) > 60;
                assert!(verts.iter().all(|v| v.pos[2] > -16.0));
                assert!(n < 75 || verts.is_empty(), "it is over");
            }
            assert!(both, "told at {told}, over {slides} frames: not both ends");
        }
        let (mut fx, pack) = client();
        let nova = Of::acting(pack.find("frost_nova").expect("the row") + 1);
        for n in 0..20 {
            let at = if n < 5 { Vec3::ZERO } else { there };
            let verts = frame(&mut fx, fast, at, |fx| fx.blinks(KEY, nova));
            assert!(verts.is_empty());
        }
    }
}
