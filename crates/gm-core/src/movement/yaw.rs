//! A wire yaw's sine and cosine, the same bits on every target (PROTOCOL.md 7.2).
//!
//! The wire carries a yaw as tenths of a degree, `0..3600`, and both sides turn it into
//! `w as f32 / 10.0` (gm-net's `quant::wire_to_yaw`). Its angle is taken as it always was,
//! `yaw.to_radians()` in f32; its sine and cosine are worked in f64 by `+ - * /` alone, which
//! IEEE 754 fixes to the bit on every target, and rounded once to f32: the nearest f32 at
//! every one of the 3,600 yaws (measured against an 80-digit series, 2026-12-24). The Linux
//! server's own maths (glibc 2.39, x86-64) rounds the other way at 84 of the 7,200 values, by
//! one unit in the last place each; the four lists below name them, so that every target
//! gives the server's bits and nothing the server ever did moves.

/// π/2 in two parts: its first 33 bits, so that up to four times it is exact, and the rest.
const PIO2_HI: f64 = f64::from_bits(0x3ff9_21fb_5000_0000);
const PIO2_LO: f64 = f64::from_bits(0x3e51_10b4_611a_6263);
/// Taylor's coefficients: `sin r = r + r³ (S[0] + r² (S[1] + ...))` and
/// `cos r = 1 + r² (C[0] + r² (C[1] + ...))`, on a quarter turn about zero.
const S: [f64; 7] = [
    -1.0 / 6.0,
    1.0 / 120.0,
    -1.0 / 5_040.0,
    1.0 / 362_880.0,
    -1.0 / 39_916_800.0,
    1.0 / 6_227_020_800.0,
    -1.0 / 1_307_674_368_000.0,
];
const C: [f64; 7] = [
    -1.0 / 2.0,
    1.0 / 24.0,
    -1.0 / 720.0,
    1.0 / 40_320.0,
    -1.0 / 3_628_800.0,
    1.0 / 479_001_600.0,
    -1.0 / 87_178_291_200.0,
];

// The wire yaws (tenths of a degree) whose sine or cosine the server rounds one unit in the
// last place away from zero, or toward it, from the nearest f32.
const SIN_AWAY: [u16; 31] = [
    61, 109, 116, 129, 130, 136, 146, 190, 202, 220, 425, 1364, 1387, 1402, 1405, 1415, 1593, 1685,
    1695, 1699, 1701, 1709, 1880, 1925, 2007, 2008, 2179, 2209, 3419, 3449, 3498,
];
const SIN_TOWARD: [u16; 13] = [
    271, 276, 293, 625, 1148, 1476, 1502, 1506, 1536, 2119, 3154, 3296, 3346,
];
const COS_AWAY: [u16; 22] = [
    465, 478, 492, 699, 762, 791, 809, 1030, 1031, 2279, 2282, 2321, 2519, 2576, 2578, 2581, 2582,
    2584, 2601, 2889, 3079, 3124,
];
const COS_TOWARD: [u16; 18] = [
    544, 558, 564, 611, 613, 1172, 1178, 1181, 1193, 1217, 1237, 2351, 2372, 2421, 2953, 2991,
    2998, 3025,
];

/// The four lists as one, in order, each yaw `(w << 2) | (part << 1) | away`, the sine's
/// part 0: what the server's rounding is looked up in.
const SERVER: [u16; SIN_AWAY.len() + SIN_TOWARD.len() + COS_AWAY.len() + COS_TOWARD.len()] =
    merged();

const fn merged<const N: usize>() -> [u16; N] {
    // In the order of their tags, `(part << 1) | away`.
    let lists: [&[u16]; 4] = [&SIN_TOWARD, &SIN_AWAY, &COS_TOWARD, &COS_AWAY];
    let (mut next, mut out, mut n) = ([0; 4], [0; N], 0);
    while n < N {
        let (mut best, mut key, mut l) = (0, u16::MAX, 0);
        while l < 4 {
            if next[l] < lists[l].len() {
                let k = (lists[l][next[l]] << 2) | l as u16;
                if k < key {
                    (best, key) = (l, k);
                }
            }
            l += 1;
        }
        out[n] = key;
        next[best] += 1;
        n += 1;
    }
    out
}

const fn in_order(list: &[u16]) -> bool {
    let mut i = 1;
    while i < list.len() {
        if list[i] <= list[i - 1] || list[i] >= 3600 {
            return false;
        }
        i += 1;
    }
    true
}
const _: () = assert!(
    in_order(&SIN_AWAY) && in_order(&SIN_TOWARD) && in_order(&COS_AWAY) && in_order(&COS_TOWARD)
);

/// The wire yaw `yaw` is, if it is one: `w as f32 / 10.0` for a `w` of `0..3600`, bit for bit.
fn wire(yaw: f32) -> Option<u16> {
    // Saturating: a NaN or a yaw below zero gives 0, one far above 3599 gives 65535.
    let w = (yaw * 10.0 + 0.5) as u16;
    (w < 3600 && (f32::from(w) / 10.0).to_bits() == yaw.to_bits()).then_some(w)
}

/// The sine and cosine of `yaw` in degrees: the server's bits for a wire yaw, the platform's
/// for any other. Kept out of line: the browser builds call it from a score of places.
#[inline(never)]
pub(super) fn yaw_sin_cos(yaw: f32) -> (f32, f32) {
    match wire(yaw) {
        Some(w) => sin_cos(w),
        None => yaw.to_radians().sin_cos(),
    }
}

/// The sine and cosine of wire yaw `w`'s angle, as the Linux server's maths gives them.
fn sin_cos(w: u16) -> (f32, f32) {
    let (s, c) = nearest(w);
    (server(w, 0, s), server(w, 1, c))
}

/// The nearest f32s to the sine and cosine of wire yaw `w`'s angle.
fn nearest(w: u16) -> (f32, f32) {
    let x = f64::from((f32::from(w) / 10.0).to_radians());
    // The nearest quarter turn, and the angle from it.
    let q = (w + 450) / 900;
    let r = (x - f64::from(q) * PIO2_HI) - f64::from(q) * PIO2_LO;
    let r2 = r * r;
    let (mut ps, mut pc) = (S[6], C[6]);
    for (s, c) in S[..6].iter().zip(&C[..6]).rev() {
        ps = ps * r2 + s;
        pc = pc * r2 + c;
    }
    let (sin_r, cos_r) = (r + r * r2 * ps, 1.0 + r2 * pc);
    let (s, c) = match q & 3 {
        0 => (sin_r, cos_r),
        1 => (cos_r, -sin_r),
        2 => (-sin_r, -cos_r),
        _ => (-cos_r, sin_r),
    };
    (s as f32, c as f32)
}

/// `nearest`, moved a unit in the last place where the server's maths rounds the other way.
fn server(w: u16, part: u16, nearest: f32) -> f32 {
    let bits = nearest.to_bits();
    match SERVER.binary_search_by_key(&((w << 1) | part), |e| e >> 1) {
        Ok(i) if SERVER.get(i).is_some_and(|e| e & 1 == 1) => f32::from_bits(bits + 1),
        Ok(_) => f32::from_bits(bits - 1),
        Err(_) => nearest,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every wire yaw is known for itself and nothing else is: its neighbours, a negative
    /// zero, a full turn and what is not a number.
    #[test]
    fn a_wire_yaw_is_known_by_its_bits() {
        for w in 0..3600u16 {
            let yaw = f32::from(w) / 10.0;
            assert_eq!(wire(yaw), Some(w));
            assert_eq!(wire(yaw.next_up()), None, "{w}");
            assert_eq!(wire(yaw.next_down()), None, "{w}");
        }
        for yaw in [-0.0, -0.1, 360.0, 3600.0, 1e9, f32::INFINITY, f32::NAN] {
            assert_eq!(wire(yaw), None, "{yaw}");
        }
    }

    /// The routine gives the nearest f32 at every wire yaw, judged by the f64 maths of the
    /// machine the test runs on rounded once (its error is far below the hardest yaw's
    /// distance from a rounding boundary, 1.3e-4 of a unit); and the lists move their yaws,
    /// and only theirs, by one unit in the last place.
    #[test]
    fn the_routine_is_the_nearest_and_the_lists_move_their_yaws() {
        let step = |away: &[u16], toward: &[u16], w: u16| {
            i64::from(away.contains(&w)) - i64::from(toward.contains(&w))
        };
        for w in 0..3600u16 {
            let x = f64::from((f32::from(w) / 10.0).to_radians());
            let (s, c) = nearest(w);
            assert_eq!((s, c), (x.sin() as f32, x.cos() as f32), "{w}");
            let (ss, cc) = sin_cos(w);
            let moved = |a: f32, b: f32| i64::from(a.to_bits()) - i64::from(b.to_bits());
            assert_eq!(moved(ss, s), step(&SIN_AWAY, &SIN_TOWARD, w), "{w}");
            assert_eq!(moved(cc, c), step(&COS_AWAY, &COS_TOWARD, w), "{w}");
        }
    }
}
