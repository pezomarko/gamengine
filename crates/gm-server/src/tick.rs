//! Tick scheduling and timing metrics. Uses tokio's clock so turmoil's paused time works.

use std::time::Duration;

use gm_core::tick::{Tick, TickRate};
use gm_core::tuning::pace_of;
use tokio::time::Instant;

/// Absolute-timeline scheduler: tick `n` is due at `start + (n - first) * period`, the
/// period being the rate's by the wall clock, longer the slower the zone's pace (GM.md 2).
pub struct TickScheduler {
    rate: TickRate,
    pace: f32,
    period: Duration,
    start: Instant,
    /// The tick that was due at `start`: 0 until the timeline is begun again.
    first: u64,
    tick: u64,
    /// Falling further behind than this resets the timeline instead of catching up.
    resync_after: Duration,
}

impl TickScheduler {
    pub fn new(rate: TickRate, pace: f32, start: Instant) -> Self {
        let pace = pace_of(pace);
        TickScheduler {
            rate,
            pace,
            period: rate.period().div_f64(pace as f64),
            start,
            first: 0,
            tick: 0,
            resync_after: Duration::from_secs(1),
        }
    }

    pub fn tick(&self) -> u64 {
        self.tick
    }

    /// What a tick takes by the wall clock.
    pub fn period(&self) -> Duration {
        self.period
    }

    pub fn next_deadline(&self) -> Instant {
        self.start + self.period * ((self.tick - self.first) as u32)
    }

    /// Another pace from the current tick on: that one stays due when it was, and the next
    /// is due one new period after it, so nothing is skipped and nothing caught up on.
    pub fn set_pace(&mut self, pace: f32) {
        let pace = pace_of(pace);
        if pace == self.pace {
            return;
        }
        self.start = self.next_deadline();
        self.first = self.tick;
        self.pace = pace;
        self.period = self.rate.period().div_f64(pace as f64);
    }

    /// The ticks that go by in `wall`, a begun one counted whole.
    pub fn ticks_in(&self, wall: Duration) -> Tick {
        (wall.as_secs_f64() / self.period.as_secs_f64()).ceil() as Tick
    }

    /// The milliseconds of the wall clock `ticks` take.
    pub fn wall_ms(&self, ticks: Tick) -> u32 {
        (self.rate.ticks_to_ms(ticks) as f64 / self.pace as f64).round() as u32
    }

    /// The seconds of the wall clock `secs` seconds of the game take, a begun one whole.
    pub fn wall_secs(&self, secs: u32) -> u32 {
        self.wall_ms(secs.saturating_mul(self.rate.hz()))
            .div_ceil(1000)
    }

    pub fn advance(&mut self) {
        self.tick += 1;
    }

    /// If `now` is more than `resync_after` past the current deadline, restart the timeline at
    /// `now` and return how far behind we were.
    pub fn resync_if_behind(&mut self, now: Instant) -> Option<Duration> {
        let deadline = self.next_deadline();
        let behind = now.saturating_duration_since(deadline);
        if behind > self.resync_after {
            self.start = now;
            self.first = self.tick;
            Some(behind)
        } else {
            None
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Summary {
    pub count: u64,
    pub mean_us: f64,
    /// The median tick of the window.
    pub p50_us: f64,
    pub p99_us: f64,
    pub max_us: f64,
    pub late_mean_us: f64,
    pub late_max_us: f64,
    /// Ticks that took longer than the period, by the wall.
    pub overruns: u64,
    /// The most processor time a tick took of its own thread, and the ticks that took more
    /// of it than the period: a zone that does too much, not a machine that was elsewhere.
    pub own_max_us: f64,
    pub own_overruns: u64,
}

/// The processor time this thread has had. A tick is one call on one thread, so the time a
/// loaded machine gave to others in the middle of it is not in the difference of two (nor
/// is the share of the snapshots that rayon's threads build). Where the system does not say,
/// the wall.
#[cfg(target_os = "linux")]
pub fn own_time() -> Duration {
    let t = rustix::time::clock_gettime(rustix::time::ClockId::ThreadCPUTime);
    Duration::new(t.tv_sec as u64, t.tv_nsec as u32)
}
#[cfg(not(target_os = "linux"))]
pub fn own_time() -> Duration {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    START.get_or_init(std::time::Instant::now).elapsed()
}

/// Tick duration and lateness statistics for the current report window and for the whole run.
pub struct TickMetrics {
    period: Duration,
    window: Vec<u32>,
    window_late_sum: u64,
    window_late_max: u32,
    window_overruns: u64,
    window_own_max: u32,
    window_own_overruns: u64,
    total_count: u64,
    total_sum_us: u64,
    total_max_us: u32,
    total_late_max_us: u32,
    total_overruns: u64,
}

impl TickMetrics {
    pub fn new(period: Duration) -> Self {
        TickMetrics {
            period,
            window: Vec::with_capacity(4096),
            window_late_sum: 0,
            window_late_max: 0,
            window_overruns: 0,
            window_own_max: 0,
            window_own_overruns: 0,
            total_count: 0,
            total_sum_us: 0,
            total_max_us: 0,
            total_late_max_us: 0,
            total_overruns: 0,
        }
    }

    /// What a tick may take, from here on.
    pub fn set_period(&mut self, period: Duration) {
        self.period = period;
    }

    /// One tick: how late it began, how long it took by the wall, and of its own thread.
    pub fn record(&mut self, lateness: Duration, work: Duration, own: Duration) {
        let own_us = own.as_micros().min(u32::MAX as u128) as u32;
        self.window_own_max = self.window_own_max.max(own_us);
        self.window_own_overruns += (own > self.period) as u64;
        let work_us = work.as_micros().min(u32::MAX as u128) as u32;
        let late_us = lateness.as_micros().min(u32::MAX as u128) as u32;
        let overrun = work > self.period;
        self.window.push(work_us);
        self.window_late_sum += late_us as u64;
        self.window_late_max = self.window_late_max.max(late_us);
        self.window_overruns += overrun as u64;
        self.total_count += 1;
        self.total_sum_us += work_us as u64;
        self.total_max_us = self.total_max_us.max(work_us);
        self.total_late_max_us = self.total_late_max_us.max(late_us);
        self.total_overruns += overrun as u64;
    }

    pub fn summary(&self) -> Summary {
        let n = self.window.len() as u64;
        if n == 0 {
            return Summary::default();
        }
        let mut sorted = self.window.clone();
        sorted.sort_unstable();
        let p99 = sorted[((n as f64 * 0.99) as usize).min(sorted.len() - 1)];
        Summary {
            count: n,
            mean_us: sorted.iter().map(|&v| v as f64).sum::<f64>() / n as f64,
            p50_us: sorted[sorted.len() / 2] as f64,
            p99_us: p99 as f64,
            max_us: *sorted.last().unwrap() as f64,
            late_mean_us: self.window_late_sum as f64 / n as f64,
            late_max_us: self.window_late_max as f64,
            overruns: self.window_overruns,
            own_max_us: self.window_own_max as f64,
            own_overruns: self.window_own_overruns,
        }
    }

    pub fn summary_total(&self) -> Summary {
        Summary {
            count: self.total_count,
            mean_us: if self.total_count == 0 {
                0.0
            } else {
                self.total_sum_us as f64 / self.total_count as f64
            },
            p50_us: 0.0,
            p99_us: 0.0,
            max_us: self.total_max_us as f64,
            late_mean_us: 0.0,
            late_max_us: self.total_late_max_us as f64,
            overruns: self.total_overruns,
            own_max_us: 0.0,
            own_overruns: 0,
        }
    }

    pub fn reset_window(&mut self) {
        self.window.clear();
        self.window_late_sum = 0;
        self.window_late_max = 0;
        self.window_overruns = 0;
        self.window_own_max = 0;
        self.window_own_overruns = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deadlines_follow_an_absolute_timeline() {
        let start = Instant::now();
        let mut s = TickScheduler::new(TickRate::COMBAT, 1.0, start);
        assert_eq!(s.next_deadline(), start);
        s.advance();
        s.advance();
        assert_eq!(s.next_deadline(), start + Duration::from_micros(31_250));
        assert_eq!(s.tick(), 2);
    }

    #[test]
    fn resync_only_when_far_behind() {
        let start = Instant::now();
        let mut s = TickScheduler::new(TickRate::TOWN, 1.0, start);
        assert_eq!(s.resync_if_behind(start + Duration::from_millis(500)), None);
        let late = start + Duration::from_millis(1500);
        let behind = s.resync_if_behind(late).expect("should resync");
        assert_eq!(behind, Duration::from_millis(1500));
        assert_eq!(s.next_deadline(), late);
    }

    /// The ticks due in the `secs` seconds after `from`, and the longest and shortest time
    /// between two of them.
    fn run(s: &mut TickScheduler, from: Instant, secs: u64) -> (u32, Duration, Duration) {
        let end = from + Duration::from_secs(secs);
        let (mut n, mut most, mut least) = (0, Duration::ZERO, Duration::MAX);
        while s.next_deadline() < end {
            let due = s.next_deadline();
            s.advance();
            n += 1;
            let gap = s.next_deadline() - due;
            (most, least) = (most.max(gap), least.min(gap));
        }
        (n, most, least)
    }

    #[test]
    fn the_pace_is_ticks_a_wall_second() {
        let start = Instant::now();
        for (rate, pace, in_ten) in [
            (TickRate::COMBAT, 1.0, 640),
            (TickRate::COMBAT, 0.7, 448),
            (TickRate::TOWN, 0.7, 140),
            (TickRate::TOWN, 0.5, 100),
        ] {
            let mut s = TickScheduler::new(rate, pace, start);
            assert_eq!(run(&mut s, start, 10).0, in_ten, "{rate:?} at {pace}");
        }
        // Whatever is asked, a period is a time.
        for (asked, runs_at) in [(0.0, 0.5), (f32::NAN, 1.0), (100.0, 1.5)] {
            let s = TickScheduler::new(TickRate::TOWN, asked, start);
            assert_eq!(s.period(), Duration::from_millis(50).div_f64(runs_at));
        }
    }

    #[test]
    fn a_change_of_pace_neither_jumps_nor_bursts() {
        let start = Instant::now();
        let mut s = TickScheduler::new(TickRate::COMBAT, 1.0, start);
        let (quick, slow) = (s.period(), s.period().div_f64(0.7f32 as f64));
        // An hour in, where a timeline counted from tick 0 would be off by many minutes.
        let mut now = start;
        for _ in 0..3600 * 64 {
            s.advance();
        }
        for pace in [0.7, 1.0, 0.7, 1.0] {
            let (tick, due) = (s.tick(), s.next_deadline());
            s.set_pace(pace);
            let period = if pace == 1.0 { quick } else { slow };
            assert_eq!((s.tick(), s.next_deadline()), (tick, due), "to {pace}");
            assert_eq!(s.resync_if_behind(due), None);
            now = due + Duration::from_secs(10);
            let (n, most, least) = run(&mut s, due, 10);
            assert_eq!((most, least), (period, period), "to {pace}");
            assert_eq!(n, if pace == 1.0 { 640 } else { 448 });
        }
        assert!(s.next_deadline() >= now);
        // The same pace again is no change, and a zone far behind still begins anew.
        let due = s.next_deadline();
        s.set_pace(1.0);
        assert_eq!(s.next_deadline(), due);
        let late = due + Duration::from_secs(2);
        assert_eq!(s.resync_if_behind(late), Some(Duration::from_secs(2)));
        assert_eq!(s.next_deadline(), late);
    }

    #[test]
    fn wall_time_is_the_same_at_any_pace() {
        let start = Instant::now();
        let at = |pace| TickScheduler::new(TickRate::COMBAT, pace, start);
        let (quick, slow) = (at(1.0), at(0.7));
        // A way of 156.25 ms is ten ticks, or seven longer ones.
        let way = Duration::from_micros(156_250);
        assert_eq!((quick.ticks_in(way), slow.ticks_in(way)), (10, 7));
        // Any other is the same time to within the tick it is rounded up to.
        for ms in [0, 1, 20, 75, 150, 400] {
            let way = Duration::from_millis(ms);
            for s in [&quick, &slow] {
                let is = s.period() * s.ticks_in(way);
                assert!(is >= way && is < way + s.period(), "{ms} ms: {is:?}");
            }
        }
        // What is left of a wait, as the wall counts it down.
        assert_eq!((quick.wall_ms(640), slow.wall_ms(448)), (10_000, 10_000));
        assert_eq!([0, 1, 7, 30].map(|s| quick.wall_secs(s)), [0, 1, 7, 30]);
        assert_eq!([0, 1, 7, 30].map(|s| slow.wall_secs(s)), [0, 2, 10, 43]);
        for ticks in [0, 1, 7, 64, 1000, 99_999] {
            assert_eq!(quick.wall_ms(ticks), TickRate::COMBAT.ticks_to_ms(ticks));
        }
    }

    #[test]
    fn a_tick_that_waits_has_no_work_of_its_own() {
        let (t, own) = (Instant::now(), own_time());
        std::thread::sleep(Duration::from_millis(60));
        assert!(t.elapsed() >= Duration::from_millis(60));
        if cfg!(target_os = "linux") {
            assert!(own_time() - own < Duration::from_millis(20));
        }
        let own = own_time();
        let mut n = 0u64;
        while own_time() - own < Duration::from_millis(5) {
            n = std::hint::black_box(n + 1);
        }
        assert!(n > 0, "and work has");
    }

    #[test]
    fn metrics_summarise_the_window() {
        let mut m = TickMetrics::new(Duration::from_micros(1000));
        for us in [100u64, 200, 300, 400, 5000] {
            // (The slow one waited for the processor.)
            let own = Duration::from_micros(us.min(900));
            m.record(Duration::from_micros(10), Duration::from_micros(us), own);
        }
        let s = m.summary();
        assert_eq!(s.count, 5);
        assert!((s.mean_us - 1200.0).abs() < 1e-9);
        assert_eq!(s.max_us, 5000.0);
        assert_eq!(s.p99_us, 5000.0);
        assert_eq!(s.overruns, 1);
        assert_eq!((s.own_max_us, s.own_overruns), (900.0, 0));
        assert_eq!(s.late_max_us, 10.0);
        m.reset_window();
        assert_eq!(m.summary(), Summary::default());
        assert_eq!(m.summary_total().count, 5);
        assert_eq!(m.summary_total().overruns, 1);
    }
}
