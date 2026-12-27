//! The game's own time on this client (GM.md 2, `Pace`). A zone at 0.7 steps its ticks 0.7
//! times as often by the wall, each still `1 / hz` seconds of the game: whatever here counts
//! the game's seconds counts the frame's times the pace, and a tick lasts longer by the wall.
//! The hand's own things (the look, the camera, the screens, the music) stay in the wall's.

use web_time::{Duration, Instant};

use gm_core::tick::TickRate;

/// The seconds of the game that have gone since the client started: the frames' own, each at
/// the zone's pace of its time (1 where no zone is). A change of the pace changes how fast it
/// goes on, never what it says: nothing that is read off it jumps.
pub(crate) struct GameClock {
    from: Instant,
    secs: f64,
    dt: f32,
}

impl GameClock {
    pub(crate) fn new(from: Instant) -> GameClock {
        GameClock {
            from,
            secs: 0.0,
            dt: 0.0,
        }
    }

    /// A frame of `frame_dt` seconds of the wall has gone, at the zone's `pace`. Returns its
    /// seconds of the game (`dt`).
    pub(crate) fn frame(&mut self, frame_dt: f32, pace: f32) -> f32 {
        self.dt = frame_dt * pace;
        self.secs += f64::from(self.dt.max(0.0));
        self.dt
    }

    /// This frame's seconds of the game: what the prediction, the bodies, the effects and
    /// the heard scene go on by.
    pub(crate) fn dt(&self) -> f32 {
        self.dt
    }

    pub(crate) fn secs(&self) -> f32 {
        self.secs as f32
    }

    /// The same as a time, for what keeps one. (Only to be held against another of these:
    /// it is no time of the wall's.)
    pub(crate) fn now(&self) -> Instant {
        self.from + Duration::from_secs_f64(self.secs)
    }
}

/// How long a tick of a zone at `pace` lasts by the wall, seconds.
pub(crate) fn tick_secs(rate: TickRate, pace: f32) -> f32 {
    rate.dt() / pace
}

/// The pace of a test's zone by the wall: from which second on it is what.
#[cfg(test)]
#[derive(Clone, Copy)]
pub(crate) struct Paces(pub(crate) &'static [(f32, f32)]);

#[cfg(test)]
impl Paces {
    pub(crate) fn at(self, now: f32) -> f32 {
        let past = self.0.iter().rev().find(|(from, _)| *from <= now);
        past.unwrap_or(&self.0[0]).1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// At 1.0 the clock is the frames' own to the bit; a change of the pace changes how fast
    /// it goes on and not what it says.
    #[test]
    fn the_clock_is_the_wall_s_at_one_and_never_jumps() {
        let from = Instant::now();
        let mut clock = GameClock::new(from);
        let frames = [0.016_6_f32, 0.007, 0.25, 0.033_3];
        for dt in frames {
            assert_eq!(clock.frame(dt, 1.0).to_bits(), dt.to_bits());
        }
        let whole: f64 = frames.iter().map(|dt| f64::from(*dt)).sum();
        assert_eq!(clock.secs(), whole as f32);
        assert_eq!(clock.now(), from + Duration::from_secs_f64(whole));
        let was = clock.secs();
        assert_eq!(clock.frame(0.1, 0.7), 0.1 * 0.7);
        assert!((clock.secs() - was - 0.07).abs() < 1e-5);
        assert_eq!(
            tick_secs(TickRate::COMBAT, 1.0).to_bits(),
            TickRate::COMBAT.dt().to_bits()
        );
    }
}
