//! Noise for generators (docs/WORLD.md 2.1): integer arithmetic only, so a seed makes the
//! same land on every machine and every build, byte for byte.

/// Noise values are fixed point: `ONE` is 1.0.
pub const ONE: i64 = 1 << 16;

/// Value noise on an integer lattice: a pseudo-random value at every lattice point,
/// interpolated with the smoothstep `3t² − 2t³` between them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ValueNoise {
    seed: u64,
}

impl ValueNoise {
    pub const fn new(seed: u64) -> ValueNoise {
        ValueNoise { seed }
    }

    /// The value at lattice point `(x, y)`, in `-ONE..ONE`.
    pub fn lattice(&self, x: i64, y: i64) -> i64 {
        let h = mix(self.seed ^ mix(x as u64 ^ mix(y as u64)));
        (h >> 47) as i64 - ONE
    }

    /// The noise at `(x, y)` (in units) for lattice points `period` units apart, in
    /// `-ONE..ONE`.
    pub fn value(&self, x: i64, y: i64, period: u32) -> i64 {
        let p = i64::from(period.max(1));
        let (cx, cy) = (x.div_euclid(p), y.div_euclid(p));
        let sx = smooth(x.rem_euclid(p) * ONE / p);
        let sy = smooth(y.rem_euclid(p) * ONE / p);
        let south = lerp(self.lattice(cx, cy), self.lattice(cx + 1, cy), sx);
        let north = lerp(self.lattice(cx, cy + 1), self.lattice(cx + 1, cy + 1), sx);
        lerp(south, north, sy)
    }

    /// `octaves` layers of noise, each with half the period and half the amplitude of the
    /// one before and a seed of its own, summed and scaled back to `-ONE..ONE`.
    pub fn fractal(&self, x: i64, y: i64, period: u32, octaves: u32) -> i64 {
        let (mut sum, mut total) = (0i64, 0i64);
        for k in 0..octaves.clamp(1, 16) {
            let layer = ValueNoise::new(self.seed.wrapping_add(u64::from(k)));
            let amplitude = ONE >> k;
            sum += layer.value(x, y, (period >> k).max(1)) * amplitude / ONE;
            total += amplitude;
        }
        sum * ONE / total
    }
}

/// SplitMix64's finaliser.
fn mix(v: u64) -> u64 {
    let mut z = v.wrapping_add(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// `3t² − 2t³` for `t` in `0..=ONE`.
fn smooth(t: i64) -> i64 {
    t * t / ONE * (3 * ONE - 2 * t) / ONE
}

fn lerp(a: i64, b: i64, t: i64) -> i64 {
    a + (b - a) * t / ONE
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_noise_is_the_same_on_every_machine() {
        // Pinned values: integer arithmetic, so a change here is a change of the land.
        let n = ValueNoise::new(7);
        let got: Vec<i64> = [(0, 0), (1, 0), (-1, 5), (123_456, -98_765)]
            .iter()
            .map(|&(x, y)| n.lattice(x, y))
            .collect();
        assert_eq!(got, PINNED_LATTICE, "{got:?}");
        assert_eq!(n.value(0, 0, 256), n.lattice(0, 0));
        assert_eq!(n.value(256, 512, 256), n.lattice(1, 2));
        assert_eq!(
            [n.value(100, -37, 256), n.fractal(5000, 9000, 4096, 5)],
            PINNED_SMOOTH
        );
    }

    const PINNED_LATTICE: [i64; 4] = [42896, -3053, 8203, -31157];
    const PINNED_SMOOTH: [i64; 2] = [23128, 17971];

    #[test]
    fn noise_stays_in_range_and_is_smooth() {
        let n = ValueNoise::new(99);
        let mut previous = n.value(-5000, 300, 512);
        for x in -4999..5000 {
            let v = n.value(x, 300, 512);
            assert!((-ONE..ONE).contains(&v), "{v}");
            // The smoothstep's slope is at most 1.5: two lattice values ONE apart at most
            // change by 3 ONE / 512 a unit.
            assert!(
                (v - previous).abs() <= 3 * ONE / 512 + 2,
                "{x}: {previous} {v}"
            );
            previous = v;
            let f = n.fractal(x, 300, 2048, 4);
            assert!((-ONE..ONE).contains(&f), "{f}");
        }
    }
}
