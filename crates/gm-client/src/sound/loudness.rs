//! How loud a rendered sound is, as SOUND.md 7's ceiling reads it (review T5, the architect's
//! answer 2): ITU-R BS.1770-4's momentary loudness (K-weighted, 400 ms windows every 100 ms,
//! the channels summed) and its true peak (four times oversampled), over a dump's stereo
//! samples at the synthesiser's rate: what the sound's gate reads of its fight's dump
//! (`the_dump_holds_the_ceiling`), and the ceiling's choices were measured by.

use std::f64::consts::PI;

/// One biquad, direct form I, in doubles.
#[derive(Clone, Copy)]
struct Biquad {
    b: [f64; 3],
    a: [f64; 2],
    x: [f64; 2],
    y: [f64; 2],
}

impl Biquad {
    fn new(b: [f64; 3], a: [f64; 3]) -> Biquad {
        Biquad {
            b: [b[0] / a[0], b[1] / a[0], b[2] / a[0]],
            a: [a[1] / a[0], a[2] / a[0]],
            x: [0.0; 2],
            y: [0.0; 2],
        }
    }

    fn run(&mut self, x: f64) -> f64 {
        let y = self.b[0] * x + self.b[1] * self.x[0] + self.b[2] * self.x[1]
            - self.a[0] * self.y[0]
            - self.a[1] * self.y[1];
        self.x = [x, self.x[0]];
        self.y = [y, self.y[0]];
        y
    }
}

/// BS.1770's K-weighting at `rate`: its high shelf and its high pass, from the analogue
/// prototype the standard's 48 kHz coefficients are the bilinear transform of (libebur128's
/// form: at 48 kHz these are the standard's to the eighth decimal; a 997 Hz sine at full
/// scale in one channel reads -3.01 LUFS there and -2.98 at 22,050 Hz).
fn k_weighting(rate: f64) -> [Biquad; 2] {
    let (f0, gain_db, q) = (
        1_681.974_450_955_533,
        3.999_843_853_973_347,
        0.707_175_236_955_419_6,
    );
    let k = (PI * f0 / rate).tan();
    let vh = 10f64.powf(gain_db / 20.0);
    let vb = vh.powf(0.499_666_774_154_541_6);
    let a0 = 1.0 + k / q + k * k;
    let shelf = Biquad::new(
        [
            (vh + vb * k / q + k * k) / a0,
            2.0 * (k * k - vh) / a0,
            (vh - vb * k / q + k * k) / a0,
        ],
        [1.0, 2.0 * (k * k - 1.0) / a0, (1.0 - k / q + k * k) / a0],
    );
    let (f0, q) = (38.135_470_876_024_44, 0.500_327_037_323_877_3);
    let k = (PI * f0 / rate).tan();
    let a0 = 1.0 + k / q + k * k;
    let pass = Biquad::new(
        [1.0, -2.0, 1.0],
        [1.0, 2.0 * (k * k - 1.0) / a0, (1.0 - k / q + k * k) / a0],
    );
    [shelf, pass]
}

/// The loudest momentary loudness (LUFS) of interleaved stereo `samples` at `rate`: the mean
/// square of each K-weighted channel over 400 ms, every 100 ms, summed, as -0.691 + 10 log10.
/// `None` for less than one window.
pub fn loudest_momentary(samples: &[f32], rate: u32) -> Option<f64> {
    let frames = samples.len() / 2;
    let (window, hop) = ((rate as usize * 4) / 10, rate as usize / 10);
    if frames < window || hop == 0 {
        return None;
    }
    // Each hop's sum of squares, both channels together.
    let mut filters = [k_weighting(rate as f64), k_weighting(rate as f64)];
    let mut hops = Vec::with_capacity(frames / hop + 1);
    let mut sum = 0.0;
    for i in 0..frames {
        for (c, f) in filters.iter_mut().enumerate() {
            let shelved = f[0].run(samples[2 * i + c] as f64);
            let x = f[1].run(shelved);
            sum += x * x;
        }
        if (i + 1) % hop == 0 {
            hops.push(sum);
            sum = 0.0;
        }
    }
    let per = window / hop;
    hops.windows(per)
        .map(|w| w.iter().sum::<f64>() / window as f64)
        .map(|z| -0.691 + 10.0 * z.max(1e-20).log10())
        .max_by(f64::total_cmp)
}

/// The true peak (dBTP) of interleaved stereo `samples`: each channel four times oversampled
/// through a windowed sinc of 12 taps a phase (BS.1770-4 Annex 2's order), its largest
/// magnitude. A sample peak is a lower bound of it.
pub fn true_peak(samples: &[f32]) -> f64 {
    const PHASES: usize = 4;
    const TAPS: usize = 12;
    let taps: Vec<[f64; TAPS]> = (0..PHASES)
        .map(|p| {
            let mut t = [0.0; TAPS];
            for (k, v) in t.iter_mut().enumerate() {
                // The tap's distance from the interpolated point, in input samples.
                let x = (k as f64 - (TAPS / 2) as f64 + 1.0) - p as f64 / PHASES as f64;
                let sinc = if x.abs() < 1e-12 {
                    1.0
                } else {
                    (PI * x).sin() / (PI * x)
                };
                // A Blackman window over the taps' span.
                let n = (x + TAPS as f64 / 2.0) / TAPS as f64;
                let w = 0.42 - 0.5 * (2.0 * PI * n).cos() + 0.08 * (4.0 * PI * n).cos();
                *v = sinc * w;
            }
            t
        })
        .collect();
    let frames = samples.len() / 2;
    let mut peak = 0.0_f64;
    for c in 0..2 {
        let at = |i: isize| -> f64 {
            if i < 0 || i as usize >= frames {
                0.0
            } else {
                samples[2 * i as usize + c] as f64
            }
        };
        for i in 0..frames as isize {
            peak = peak.max(at(i).abs());
            for t in &taps[1..] {
                let mut y = 0.0;
                for (k, v) in t.iter().enumerate() {
                    y += v * at(i + k as isize - (TAPS / 2) as isize + 1);
                }
                peak = peak.max(y.abs());
            }
        }
    }
    20.0 * peak.max(1e-10).log10()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sine(rate: u32, hz: f64, amp: f64, secs: f64, both: bool) -> Vec<f32> {
        let n = (rate as f64 * secs) as usize;
        (0..n)
            .flat_map(|i| {
                let v = (amp * (2.0 * PI * hz * i as f64 / rate as f64).sin()) as f32;
                [v, if both { v } else { 0.0 }]
            })
            .collect()
    }

    /// BS.1770's calibration: a 997 Hz sine at 0 dBFS in one channel reads -3.01 LUFS; in
    /// both, 3 dB more. At the synthesiser's 22,050 Hz, within a tenth of a unit.
    #[test]
    fn a_sine_reads_its_loudness_and_its_peak() {
        let rate = 22_050;
        let one = loudest_momentary(&sine(rate, 997.0, 1.0, 2.0, false), rate).unwrap();
        assert!((one + 3.01).abs() < 0.1, "{one}");
        let both = loudest_momentary(&sine(rate, 997.0, 0.5, 2.0, true), rate).unwrap();
        assert!((both - (-3.01 - 6.02 + 3.01)).abs() < 0.1, "{both}");
        // A sine's true peak is its amplitude, whatever its samples catch of it.
        let tp = true_peak(&sine(rate, 5_000.0, 0.5, 0.5, true));
        assert!((tp + 6.02).abs() < 0.2, "{tp}");
        assert!(loudest_momentary(&[0.0; 100], rate).is_none());
    }
}
