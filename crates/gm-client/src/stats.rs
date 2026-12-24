//! Frame timing and memory measurements. Every `bench:` line is parsed by scripts/check-perf.sh.

use web_time::Instant;

#[cfg(not(target_arch = "wasm32"))]
use crate::avatars::Avatars;
#[cfg(not(target_arch = "wasm32"))]
use crate::render::Renderer;

#[derive(Default)]
pub struct FrameStats {
    frame_ms: Vec<f32>,
    start: Option<Instant>,
    last: Option<Instant>,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Report {
    pub frames: usize,
    pub seconds: f64,
    pub fps_avg: f64,
    pub ms_avg: f32,
    pub ms_p50: f32,
    pub ms_p99: f32,
    pub ms_max: f32,
    /// Which frame was the slowest (0 = the first counted): a hitch at the start is a
    /// warm-up, one in the middle is a stall.
    pub max_at: usize,
}

impl FrameStats {
    pub fn new() -> Self {
        Self::default()
    }

    /// Call once per presented frame.
    pub fn frame(&mut self) {
        let now = Instant::now();
        match self.last {
            Some(last) => self.frame_ms.push((now - last).as_secs_f32() * 1000.0),
            None => self.start = Some(now),
        }
        self.last = Some(now);
    }

    pub fn frames(&self) -> usize {
        self.frame_ms.len()
    }

    /// A duration measured by the caller, in milliseconds: a part of a frame (`Parts`).
    #[cfg(not(target_arch = "wasm32"))]
    pub fn push_ms(&mut self, ms: f32) {
        self.frame_ms.push(ms);
    }

    /// Statistics over the frames since `since_frame`.
    pub fn report_since(&self, since_frame: usize) -> Report {
        let slice = &self.frame_ms[since_frame.min(self.frame_ms.len())..];
        if slice.is_empty() {
            return Report::default();
        }
        let max_at = slice
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(b.1))
            .map_or(0, |(i, _)| i);
        let mut sorted = slice.to_vec();
        sorted.sort_by(|a, b| a.total_cmp(b));
        let n = sorted.len();
        let seconds = sorted.iter().map(|&v| v as f64).sum::<f64>() / 1000.0;
        Report {
            frames: n,
            seconds,
            fps_avg: n as f64 / seconds.max(1e-9),
            ms_avg: (seconds * 1000.0 / n as f64) as f32,
            ms_p50: sorted[n / 2],
            ms_p99: sorted[((n as f64 * 0.99) as usize).min(n - 1)],
            ms_max: sorted[n - 1],
            max_at,
        }
    }

    pub fn report(&self) -> Report {
        self.report_since(0)
    }
}

/// A headless frame in its two parts (`bench: cpu_ms_avg=...`, BUILDING.md "The reference
/// machine"): what the processor did from the frame's start until its commands were handed
/// to the GPU, and how long it then waited for the GPU to finish them. On a machine with a
/// slow processor and a fast GPU the first is the frame; on the other kind the second is.
/// Both are by the clock on the wall, so on a machine that is doing other work they hold
/// the time this program was kept off the processor; `process_cpu_ms_avg` beside them is
/// the processor time the process was given (all its threads, the driver's too), a frame.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Default)]
pub struct Parts {
    cpu: FrameStats,
    gpu_wait: FrameStats,
}

#[cfg(not(target_arch = "wasm32"))]
impl Parts {
    /// One frame: its start, the moment its commands were submitted, the moment the GPU
    /// was done with them.
    pub fn frame(&mut self, start: Instant, submitted: Instant, done: Instant) {
        self.cpu.push_ms((submitted - start).as_secs_f32() * 1000.0);
        self.gpu_wait
            .push_ms((done - submitted).as_secs_f32() * 1000.0);
    }

    /// The line of a run, or nothing when no frame was measured. `process_cpu_ms`: the
    /// processor time the process used over those frames (`process_cpu_ms` then and now).
    pub fn line(&self, process_cpu_ms: f64) -> Option<String> {
        let (c, g) = (self.cpu.report(), self.gpu_wait.report());
        (c.frames > 0).then(|| {
            format!(
                "bench: cpu_ms_avg={:.3} cpu_ms_p50={:.3} cpu_ms_p99={:.3} cpu_ms_max={:.3} \
                 gpu_wait_ms_avg={:.3} gpu_wait_ms_p50={:.3} gpu_wait_ms_p99={:.3} gpu_wait_ms_max={:.3} \
                 process_cpu_ms_avg={:.3}",
                c.ms_avg,
                c.ms_p50,
                c.ms_p99,
                c.ms_max,
                g.ms_avg,
                g.ms_p50,
                g.ms_p99,
                g.ms_max,
                process_cpu_ms / c.frames as f64
            )
        })
    }
}

/// The processor time this process has used so far, all its threads together, in
/// milliseconds (`/proc/self/stat`: user and system time, in hundredths of a second); zero
/// where there is no such file.
#[cfg(not(target_arch = "wasm32"))]
pub fn process_cpu_ms() -> f64 {
    std::fs::read_to_string("/proc/self/stat")
        .ok()
        .and_then(|stat| stat_cpu_ticks(&stat))
        .map_or(0.0, |ticks| ticks as f64 * 10.0)
}

/// `utime + stime` of a `/proc/<pid>/stat` line: its fields 14 and 15, counted after the
/// program's name, which is in brackets and may itself hold spaces and brackets.
#[cfg(not(target_arch = "wasm32"))]
fn stat_cpu_ticks(stat: &str) -> Option<u64> {
    let (_, rest) = stat.rsplit_once(')')?;
    let mut fields = rest.split_ascii_whitespace();
    let user: u64 = fields.nth(11)?.parse().ok()?;
    let system: u64 = fields.next()?.parse().ok()?;
    Some(user + system)
}

/// `(VmRSS, VmHWM)` in bytes from /proc; zeros where unavailable.
#[cfg(not(target_arch = "wasm32"))]
pub fn rss_bytes() -> (u64, u64) {
    let Ok(status) = std::fs::read_to_string("/proc/self/status") else {
        return (0, 0);
    };
    let field = |name: &str| -> u64 {
        status
            .lines()
            .find_map(|l| l.strip_prefix(name))
            .and_then(|rest| {
                rest.trim()
                    .trim_end_matches("kB")
                    .trim()
                    .parse::<u64>()
                    .ok()
            })
            .map_or(0, |kb| kb * 1024)
    };
    (field("VmRSS:"), field("VmHWM:"))
}

#[cfg(not(target_arch = "wasm32"))]
pub fn binary_bytes() -> u64 {
    std::env::current_exe()
        .and_then(std::fs::metadata)
        .map(|m| m.len())
        .unwrap_or(0)
}

#[cfg(not(target_arch = "wasm32"))]
pub fn print_bench(
    report: &Report,
    info: &wgpu::AdapterInfo,
    mode: &str,
    faces_visible: usize,
    faces_total: usize,
    draw_calls: usize,
) {
    let (rss, peak) = rss_bytes();
    println!(
        "bench: mode={mode} adapter=\"{}\" backend={:?} device_type={:?} driver=\"{} {}\"",
        info.name, info.backend, info.device_type, info.driver, info.driver_info
    );
    println!(
        "bench: frames={} seconds={:.3} fps_avg={:.1} frame_ms_avg={:.3} frame_ms_p50={:.3} frame_ms_p99={:.3} frame_ms_max={:.3} slowest_frame={}",
        report.frames,
        report.seconds,
        report.fps_avg,
        report.ms_avg,
        report.ms_p50,
        report.ms_p99,
        report.ms_max,
        report.max_at
    );
    println!(
        "bench: peak_rss_bytes={peak} rss_bytes={rss} binary_bytes={}",
        binary_bytes()
    );
    println!(
        "bench: faces_visible={faces_visible} faces_total={faces_total} draw_calls={draw_calls}"
    );
}

#[cfg(not(target_arch = "wasm32"))]
/// The scenery line of a run (LOOK.md 16): the props of the map, the pack's models on the
/// GPU, and what the last frame drew of them. Printed when the map has props.
pub fn print_bench_scenery(renderer: &Renderer) {
    let s = &renderer.scenery;
    if s.placed() == 0 {
        return;
    }
    println!(
        "scenery: props={} models={} instances={} triangles={} draws={}",
        s.placed(),
        s.drawn.models,
        s.drawn.instances,
        s.drawn.triangles,
        s.drawn.draws
    );
}

#[cfg(not(target_arch = "wasm32"))]
/// The avatar line of a run (MODELS.md 11), parsed by scripts/check-avatars.sh. Printed when
/// any character was drawn.
pub fn print_bench_avatars(report: &Report, avatars: &Avatars, renderer: &Renderer) {
    let c = &renderer.characters;
    if c.drawn == 0 {
        return;
    }
    let s = avatars.stats();
    let (cache_bytes, cache_cap) = avatars
        .cache
        .as_ref()
        .map_or((0, 0), |c| (c.loader.disk.total(), c.loader.disk.cap()));
    let (_, peak) = rss_bytes();
    println!(
        "avatars: characters={} with_model={} triangles={} models_ready={} models_pending={} gpu_bytes={} model_gpu_bytes={} \
         cache_bytes={cache_bytes} cache_cap_bytes={cache_cap} fetched={} fetched_bytes={} disk_hits={} failed={} refused={} \
         gpu_evictions={} gpu_deferred={} fps_avg={:.1} frame_ms_p99={:.3} peak_rss_bytes={peak}",
        c.drawn,
        avatars.with_model,
        c.triangles,
        s.ready,
        avatars.cache.as_ref().map_or(0, |c| c.pending()),
        c.gpu_bytes(),
        s.gpu_bytes,
        s.fetched,
        s.fetched_bytes,
        s.disk_hits,
        s.failed,
        s.refused,
        s.gpu_evictions,
        s.gpu_deferred,
        report.fps_avg,
        report.ms_p99,
    );
    // What the bodies' effects drew a frame and the bytes uploaded for them (LOOK.md 13.6),
    // what the crowd fought with (`--crowd-fx`), and what a late kind's first frame took.
    let fx = &avatars.fx_drawn;
    let kinds = avatars.crowd_fx();
    let first = avatars
        .first_frame_ms()
        .map_or(String::new(), |(n, ms, after)| {
            format!(" fx_first_frame={n} fx_first_ms={ms:.3} fx_after_ms={after:.3}")
        });
    println!(
        "bench: fx_frames={} {} crowd_fx={kinds}{first}",
        fx.frames,
        fx.fields()
    );
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn a_frames_parts_are_the_processors_and_the_wait() {
        let mut parts = Parts::default();
        assert!(parts.line(0.0).is_none(), "no frame, no line");
        let t = Instant::now();
        // Three frames: 2 ms, 4 ms and 6 ms of the processor, 1 ms, 1 ms and 10 ms of waiting.
        for (cpu, wait) in [(2, 1), (4, 1), (6, 10)] {
            let submitted = t + Duration::from_millis(cpu);
            parts.frame(t, submitted, submitted + Duration::from_millis(wait));
        }
        // The process was given 30 ms of processor over the three.
        let line = parts.line(30.0).expect("three frames");
        assert_eq!(
            line,
            "bench: cpu_ms_avg=4.000 cpu_ms_p50=4.000 cpu_ms_p99=6.000 cpu_ms_max=6.000 \
             gpu_wait_ms_avg=4.000 gpu_wait_ms_p50=1.000 gpu_wait_ms_p99=10.000 gpu_wait_ms_max=10.000 \
             process_cpu_ms_avg=10.000"
        );
        // The gates read `bench: frames=` and `frame_ms_*` by name: this line has neither.
        assert!(!line.contains("frame_ms") && !line.contains("frames="));
    }

    #[test]
    fn the_processor_time_is_read_past_a_name_with_spaces_and_brackets() {
        // pid (name) state ppid pgrp session tty tpgid flags minflt cminflt majflt cmajflt utime stime ...
        let stat =
            "4242 (gm client) x)) R 1 4242 4242 0 -1 4194304 900 0 3 0 250 17 0 0 20 0 9 0 1";
        assert_eq!(stat_cpu_ticks(stat), Some(267));
        assert_eq!(stat_cpu_ticks("no brackets here"), None);
        assert_eq!(stat_cpu_ticks("1 (short) R 1 2"), None);
        // This process has a stat file where the tests run, and has used some processor.
        if std::path::Path::new("/proc/self/stat").exists() {
            assert!(process_cpu_ms() >= 0.0);
        }
    }
}
