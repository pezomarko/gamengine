//! The music's curves in `f64`, the same bits in every build (MUSIC.md 3.6): IEEE's four
//! operations, `floor` and `sqrt`, and short series. `gm_model::det` is the synthesiser's
//! kind in `f32`; a voice's cursor and the clock need more than an `f32` holds (MUSIC.md 5.1),
//! so the music's own are here, in the same spirit.

/// `ln 2`, split so that `k * LN2_HI` is exact for the `k` an exponent needs (fdlibm's).
const LN2_HI: f64 = 0.693_147_180_369_123_8;
const LN2_LO: f64 = 1.908_214_929_270_587_7e-10;
const LN2: f64 = std::f64::consts::LN_2;
const INV_LN2: f64 = std::f64::consts::LOG2_E;
const LN10: f64 = std::f64::consts::LN_10;
const HALF_PI: f64 = std::f64::consts::FRAC_PI_2;

/// `2^k` for a whole `k` the exponent of an `f64` holds.
fn pow2i(k: i64) -> f64 {
    let k = k.clamp(-1022, 1023);
    f64::from_bits(((k + 1023) as u64) << 52)
}

/// `e^r` for `|r|` up to ln 2 / 2: its series to the sixteenth power, by Horner.
fn exp_small(r: f64) -> f64 {
    let mut p = 1.0;
    for n in (1..=16).rev() {
        p = 1.0 + r * p / n as f64;
    }
    p
}

/// `e^x`, to a few units in the last place, for `x` from -700 to 700 (clamped there).
pub fn exp(x: f64) -> f64 {
    let x = x.clamp(-700.0, 700.0);
    let k = (x * INV_LN2 + 0.5).floor();
    let r = (x - k * LN2_HI) - k * LN2_LO;
    exp_small(r) * pow2i(k as i64)
}

/// `2^x`: the whole octaves exactly, the rest by the series.
pub fn exp2(x: f64) -> f64 {
    let x = x.clamp(-1000.0, 1000.0);
    let k = (x + 0.5).floor();
    exp_small((x - k) * LN2) * pow2i(k as i64)
}

/// A gain of `db` decibels: `10^(db / 20)`.
pub fn db(db: f64) -> f64 {
    exp(db * LN10 / 20.0)
}

/// `sin r` and `cos r` for `|r|` up to pi / 4, by their series.
fn sin_cos_small(r: f64) -> (f64, f64) {
    let r2 = r * r;
    let (mut s, mut c) = (1.0, 1.0);
    // sin r = r (1 - r²/(2·3) (1 - r²/(4·5) (...))), cos r = 1 - r²/(1·2) (1 - r²/(3·4) (...)).
    for n in (1..=9).rev() {
        let k = 2 * n;
        s = 1.0 - r2 / ((k * (k + 1)) as f64) * s;
        c = 1.0 - r2 / (((k - 1) * k) as f64) * c;
    }
    (r * s, c)
}

/// `sin x` and `cos x`, by reduction to a quarter turn and the series.
pub fn sin_cos(x: f64) -> (f64, f64) {
    let k = (x / HALF_PI + 0.5).floor();
    // pi / 2 in two parts, so that the reduction keeps the bits of a small `x`.
    let r = (x - k * HALF_PI) - k * 6.123_233_995_736_766e-17;
    let (s, c) = sin_cos_small(r);
    match (k as i64).rem_euclid(4) {
        0 => (s, c),
        1 => (c, -s),
        2 => (-s, -c),
        _ => (-c, s),
    }
}

/// The nearest whole number, a half going up (MUSIC.md 3.2: a voice starts on the nearest
/// sample).
pub fn half_up(x: f64) -> i64 {
    (x + 0.5).floor() as i64
}

/// `n * rate / 1000` samples, the nearest, a half going up: milliseconds to samples, exactly.
pub fn ms_to_samples(ms: u32, rate: u32) -> u64 {
    (u64::from(ms) * u64::from(rate) * 2 + 1000) / 2000
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64, rel: f64) -> bool {
        (a - b).abs() <= rel * b.abs().max(1e-300)
    }

    #[test]
    fn the_curves_agree_with_the_platform_to_the_last_bits() {
        // The platform's curves are the yardstick here and nowhere else: a few units in the
        // last place, over the ranges the player uses.
        for i in -2000..=2000 {
            let x = i as f64 / 37.0;
            assert!(close(exp(x), x.exp(), 4e-15), "exp({x})");
            assert!(close(exp2(x / 10.0), (x / 10.0).exp2(), 4e-15), "exp2({x})");
            let (s, c) = sin_cos(x / 10.0);
            assert!((s - (x / 10.0).sin()).abs() < 3e-16, "sin({x})");
            assert!((c - (x / 10.0).cos()).abs() < 3e-16, "cos({x})");
        }
        assert!(close(db(-8.0), 10f64.powf(-0.4), 4e-15));
        assert_eq!(exp2(1.0), 2.0);
        assert_eq!(exp2(-2.0), 0.25);
    }

    #[test]
    fn halves_go_up() {
        assert_eq!(half_up(9_187.5), 9_188);
        assert_eq!(half_up(137_812.5), 137_813);
        assert_eq!(half_up(-0.5), 0);
        assert_eq!(ms_to_samples(30, 22_050), 662);
        assert_eq!(ms_to_samples(160, 22_050), 3_528);
        assert_eq!(ms_to_samples(100, 44_100), 4_410);
    }
}
