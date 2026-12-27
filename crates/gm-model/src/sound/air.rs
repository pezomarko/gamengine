//! The air of a place (SOUND.md 2.2 and 3.3, since 2026-12-25; designed in the composer's
//! AIR.md, package C3): its thirteen patches, the loops a kind of air is made of, the eighteen
//! kinds, the gust that moves them, and the things that sound by themselves. Numbers, as the
//! composer's `patches.toml` and `air.toml` have them, row for row: a table in code until
//! the content's format takes it (SOUND.md 3.3 says what that would need). The client plays
//! them (`gm-client/src/sound/air.rs`).
//!
//! The patches' rows are in the composer's order, and so are each patch's parts: the noise
//! of a part is seeded by its patch's name and its place in the list (the order is part of
//! the sound). In a loop, a part with a start is a grain: it begins there, has its envelope
//! and is over after it; a part without one sounds through the whole loop (SOUND.md 2.2).

use super::{Cue, Fold, Mode, Part, Patch, Source};

/// A loop of the air: rendered at `RATE / div`, `len` samples long at that rate (and a ninth
/// more, folded over its beginning), with no movement of its own.
const fn air_loop(
    name: &'static str,
    level: f32,
    div: u8,
    len: u32,
    fold: Fold,
    parts: &'static [Part],
) -> Patch {
    Patch {
        name,
        parts,
        level,
        looped: true,
        div,
        loop_len: len,
        fold,
    }
}

/// A one-shot of the air, rendered at `RATE / div`.
const fn air_one(name: &'static str, level: f32, div: u8, parts: &'static [Part]) -> Patch {
    Patch {
        name,
        parts,
        level,
        looped: false,
        div,
        loop_len: 0,
        fold: Fold::Power,
    }
}

// The six loops: `wind` (today's, kept still), `leaves` (lower: reeds, a fire's flutter;
// higher: heather), `water` (lower: a river, a wave's wash), `murmur` (people at a distance),
// `drone` (the dungeon's: two seconds whose saws join by themselves), `howl` (wind in a gap).
// Then the seven one-shots: `bell` (on D), `anvil`, `slosh` (a mill's paddle), `creak` (its
// axle), `chirp` (a small bird's note), `pipe` (a bird of open ground's whistle), `ember` (a
// fire's pop).

pub(super) const WIND: Patch = air_loop(
    "wind",
    0.5,
    4,
    16_923,
    Fold::Power,
    &[Part::new(Source::Noise, 0.0).filter(Mode::Low, 500.0, 500.0, 0.9)],
);

pub(super) const LEAVES: Patch = air_loop(
    "leaves",
    0.3,
    1,
    59_756,
    Fold::Power,
    &[
        Part::new(Source::Noise, 0.0)
            .gain(0.3)
            .filter(Mode::Band, 2400.0, 2400.0, 1.0),
        Part::new(Source::Noise, 0.0)
            .gain(0.06)
            .filter(Mode::High, 3000.0, 3000.0, 1.1),
        Part::new(Source::Noise, 0.0)
            .start(28.9)
            .env(103.1, 54.6, 278.0)
            .gain(0.45)
            .filter(Mode::Band, 2315.0, 2573.0, 0.98),
        Part::new(Source::Noise, 0.0)
            .start(152.3)
            .env(93.0, 31.5, 177.8)
            .gain(0.45)
            .filter(Mode::Band, 2297.0, 2670.0, 0.96),
        Part::new(Source::Noise, 0.0)
            .start(269.0)
            .env(74.1, 28.1, 183.1)
            .gain(0.53)
            .filter(Mode::Band, 1744.0, 2042.0, 0.9),
        Part::new(Source::Noise, 0.0)
            .start(386.3)
            .env(75.2, 3.2, 193.7)
            .gain(0.46)
            .filter(Mode::Band, 2712.0, 2484.0, 0.88),
        Part::new(Source::Noise, 0.0)
            .start(410.9)
            .env(122.9, 2.1, 288.1)
            .gain(0.38)
            .filter(Mode::Band, 2364.0, 2049.0, 0.69),
        Part::new(Source::Noise, 0.0)
            .start(614.0)
            .env(61.5, 11.6, 205.4)
            .gain(0.46)
            .filter(Mode::Band, 2611.0, 2775.0, 0.74),
        Part::new(Source::Noise, 0.0)
            .start(704.4)
            .env(96.9, 11.9, 218.2)
            .gain(0.35)
            .filter(Mode::Band, 2657.0, 2904.0, 0.62),
        Part::new(Source::Noise, 0.0)
            .start(724.6)
            .env(91.3, 54.1, 286.0)
            .gain(0.49)
            .filter(Mode::Band, 2702.0, 2977.0, 0.72),
        Part::new(Source::Noise, 0.0)
            .start(921.0)
            .env(117.7, 18.7, 177.0)
            .gain(0.58)
            .filter(Mode::Band, 2069.0, 1847.0, 0.99),
        Part::new(Source::Noise, 0.0)
            .start(941.1)
            .env(84.8, 19.0, 278.1)
            .gain(0.51)
            .filter(Mode::Band, 2438.0, 2131.0, 0.73),
        Part::new(Source::Noise, 0.0)
            .start(1142.0)
            .env(76.3, 28.8, 175.6)
            .gain(0.46)
            .filter(Mode::Band, 1849.0, 1884.0, 0.94),
        Part::new(Source::Noise, 0.0)
            .start(1144.3)
            .env(100.3, 15.4, 270.8)
            .gain(0.52)
            .filter(Mode::Band, 2351.0, 2219.0, 0.78),
        Part::new(Source::Noise, 0.0)
            .start(1222.0)
            .env(85.1, 1.5, 283.9)
            .gain(0.46)
            .filter(Mode::Band, 2233.0, 2522.0, 0.89),
        Part::new(Source::Noise, 0.0)
            .start(1364.4)
            .env(64.7, 54.6, 291.4)
            .gain(0.37)
            .filter(Mode::Band, 2762.0, 3183.0, 1.0),
        Part::new(Source::Noise, 0.0)
            .start(1391.1)
            .env(126.3, 37.0, 276.1)
            .gain(0.57)
            .filter(Mode::Band, 1880.0, 1734.0, 0.96),
        Part::new(Source::Noise, 0.0)
            .start(1605.6)
            .env(123.7, 11.8, 178.1)
            .gain(0.48)
            .filter(Mode::Band, 2210.0, 1962.0, 0.62),
        Part::new(Source::Noise, 0.0)
            .start(1732.6)
            .env(66.0, 13.2, 254.6)
            .gain(0.42)
            .filter(Mode::Band, 2244.0, 2092.0, 0.85),
        Part::new(Source::Noise, 0.0)
            .start(1781.1)
            .env(83.4, 10.2, 286.7)
            .gain(0.58)
            .filter(Mode::Band, 2688.0, 2335.0, 0.62),
        Part::new(Source::Noise, 0.0)
            .start(1880.7)
            .env(120.2, 28.2, 255.4)
            .gain(0.42)
            .filter(Mode::Band, 1808.0, 1749.0, 0.98),
        Part::new(Source::Noise, 0.0)
            .start(1987.8)
            .env(64.5, 2.0, 258.3)
            .gain(0.43)
            .filter(Mode::Band, 2812.0, 2570.0, 0.75),
        Part::new(Source::Noise, 0.0)
            .start(2026.4)
            .env(77.9, 28.0, 289.1)
            .gain(0.36)
            .filter(Mode::Band, 2549.0, 2236.0, 0.9),
        Part::new(Source::Noise, 0.0)
            .start(2164.6)
            .env(126.2, 26.2, 282.2)
            .gain(0.44)
            .filter(Mode::Band, 2446.0, 2373.0, 0.9),
        Part::new(Source::Noise, 0.0)
            .start(2338.9)
            .env(70.8, 23.8, 166.7)
            .gain(0.59)
            .filter(Mode::Band, 2884.0, 2814.0, 0.8),
        Part::new(Source::Noise, 0.0)
            .start(2281.0)
            .env(126.5, 45.7, 299.1)
            .gain(0.42)
            .filter(Mode::Band, 2418.0, 2274.0, 0.76),
        Part::new(Source::Noise, 0.0)
            .start(2530.7)
            .env(69.0, 26.2, 187.9)
            .gain(0.6)
            .filter(Mode::Band, 2846.0, 2816.0, 0.95),
        Part::new(Source::Noise, 0.0)
            .start(2554.0)
            .env(93.8, 35.7, 230.2)
            .gain(0.59)
            .filter(Mode::Band, 2438.0, 2858.0, 0.71),
        Part::new(Source::Noise, 0.0)
            .start(69.7)
            .env(5.9, 4.5, 26.1)
            .gain(0.34)
            .filter(Mode::High, 2982.0, 2982.0, 0.91),
        Part::new(Source::Noise, 0.0)
            .start(103.2)
            .env(7.4, 4.6, 32.5)
            .gain(0.27)
            .filter(Mode::High, 3663.0, 3663.0, 0.92),
        Part::new(Source::Noise, 0.0)
            .start(196.3)
            .env(6.9, 1.4, 38.6)
            .gain(0.22)
            .filter(Mode::High, 2647.0, 2647.0, 0.88),
        Part::new(Source::Noise, 0.0)
            .start(333.6)
            .env(8.7, 5.5, 48.8)
            .gain(0.27)
            .filter(Mode::High, 2819.0, 2819.0, 0.97),
        Part::new(Source::Noise, 0.0)
            .start(422.9)
            .env(8.6, 5.5, 47.1)
            .gain(0.4)
            .filter(Mode::High, 3194.0, 3194.0, 0.75),
        Part::new(Source::Noise, 0.0)
            .start(476.1)
            .env(8.6, 4.3, 54.8)
            .gain(0.41)
            .filter(Mode::High, 2977.0, 2977.0, 1.0),
        Part::new(Source::Noise, 0.0)
            .start(543.0)
            .env(6.2, 5.2, 57.8)
            .gain(0.2)
            .filter(Mode::High, 2978.0, 2978.0, 0.85),
        Part::new(Source::Noise, 0.0)
            .start(661.1)
            .env(4.1, 1.2, 55.3)
            .gain(0.35)
            .filter(Mode::High, 3193.0, 3193.0, 1.07),
        Part::new(Source::Noise, 0.0)
            .start(725.1)
            .env(4.6, 4.8, 28.2)
            .gain(0.22)
            .filter(Mode::High, 3589.0, 3589.0, 0.85),
        Part::new(Source::Noise, 0.0)
            .start(831.3)
            .env(5.4, 1.1, 54.4)
            .gain(0.27)
            .filter(Mode::High, 3273.0, 3273.0, 1.04),
        Part::new(Source::Noise, 0.0)
            .start(911.5)
            .env(6.6, 1.1, 42.6)
            .gain(0.25)
            .filter(Mode::High, 3589.0, 3589.0, 1.09),
        Part::new(Source::Noise, 0.0)
            .start(983.2)
            .env(8.6, 4.0, 41.7)
            .gain(0.2)
            .filter(Mode::High, 3054.0, 3054.0, 0.89),
        Part::new(Source::Noise, 0.0)
            .start(1113.3)
            .env(5.5, 1.3, 56.6)
            .gain(0.38)
            .filter(Mode::High, 3473.0, 3473.0, 1.05),
        Part::new(Source::Noise, 0.0)
            .start(1163.0)
            .env(8.8, 4.4, 38.4)
            .gain(0.24)
            .filter(Mode::High, 3222.0, 3222.0, 0.92),
        Part::new(Source::Noise, 0.0)
            .start(1297.8)
            .env(4.8, 0.1, 29.3)
            .gain(0.25)
            .filter(Mode::High, 3013.0, 3013.0, 1.02),
        Part::new(Source::Noise, 0.0)
            .start(1380.2)
            .env(5.6, 1.6, 22.4)
            .gain(0.3)
            .filter(Mode::High, 3609.0, 3609.0, 1.06),
        Part::new(Source::Noise, 0.0)
            .start(1454.9)
            .env(7.9, 2.5, 49.8)
            .gain(0.3)
            .filter(Mode::High, 3241.0, 3241.0, 0.86),
        Part::new(Source::Noise, 0.0)
            .start(1507.9)
            .env(7.1, 5.4, 53.0)
            .gain(0.22)
            .filter(Mode::High, 2754.0, 2754.0, 0.75),
        Part::new(Source::Noise, 0.0)
            .start(1604.0)
            .env(4.4, 2.6, 59.7)
            .gain(0.36)
            .filter(Mode::High, 2838.0, 2838.0, 1.01),
        Part::new(Source::Noise, 0.0)
            .start(1657.0)
            .env(8.3, 5.0, 37.2)
            .gain(0.23)
            .filter(Mode::High, 2703.0, 2703.0, 0.92),
        Part::new(Source::Noise, 0.0)
            .start(1772.4)
            .env(4.9, 3.1, 57.9)
            .gain(0.24)
            .filter(Mode::High, 3501.0, 3501.0, 1.05),
        Part::new(Source::Noise, 0.0)
            .start(1878.6)
            .env(3.1, 4.7, 45.9)
            .gain(0.31)
            .filter(Mode::High, 2736.0, 2736.0, 1.04),
        Part::new(Source::Noise, 0.0)
            .start(1953.2)
            .env(3.0, 0.2, 35.4)
            .gain(0.34)
            .filter(Mode::High, 3282.0, 3282.0, 0.88),
        Part::new(Source::Noise, 0.0)
            .start(2004.8)
            .env(7.2, 4.9, 59.9)
            .gain(0.22)
            .filter(Mode::High, 3606.0, 3606.0, 0.94),
        Part::new(Source::Noise, 0.0)
            .start(2118.5)
            .env(7.4, 0.6, 37.4)
            .gain(0.39)
            .filter(Mode::High, 3075.0, 3075.0, 1.07),
        Part::new(Source::Noise, 0.0)
            .start(2233.0)
            .env(3.7, 0.9, 53.4)
            .gain(0.28)
            .filter(Mode::High, 3295.0, 3295.0, 0.81),
        Part::new(Source::Noise, 0.0)
            .start(2269.1)
            .env(4.2, 0.7, 43.2)
            .gain(0.26)
            .filter(Mode::High, 3105.0, 3105.0, 0.95),
        Part::new(Source::Noise, 0.0)
            .start(2362.2)
            .env(8.2, 2.5, 46.0)
            .gain(0.23)
            .filter(Mode::High, 3045.0, 3045.0, 0.82),
        Part::new(Source::Noise, 0.0)
            .start(2441.1)
            .env(6.1, 1.8, 58.4)
            .gain(0.31)
            .filter(Mode::High, 3484.0, 3484.0, 0.84),
        Part::new(Source::Noise, 0.0)
            .start(2586.8)
            .env(8.8, 2.8, 33.9)
            .gain(0.25)
            .filter(Mode::High, 3391.0, 3391.0, 0.93),
        Part::new(Source::Noise, 0.0)
            .start(2606.5)
            .env(4.7, 6.0, 56.2)
            .gain(0.21)
            .filter(Mode::High, 2656.0, 2656.0, 0.83),
        Part::new(Source::Noise, 0.0)
            .start(2769.7)
            .env(5.5, 3.5, 25.0)
            .gain(0.41)
            .filter(Mode::High, 2732.0, 2732.0, 0.7),
        Part::new(Source::Noise, 0.0)
            .start(2797.7)
            .env(7.7, 4.2, 44.3)
            .gain(0.22)
            .filter(Mode::High, 3441.0, 3441.0, 0.78),
        Part::new(Source::Noise, 0.0)
            .start(2934.5)
            .env(3.5, 4.2, 40.8)
            .gain(0.41)
            .filter(Mode::High, 2828.0, 2828.0, 0.96),
    ],
);

pub(super) const WATER: Patch = air_loop(
    "water",
    0.4,
    1,
    63_900,
    Fold::Power,
    &[
        Part::new(Source::Noise, 0.0)
            .gain(0.14)
            .filter(Mode::Band, 2100.0, 2100.0, 0.8),
        Part::new(Source::Noise, 0.0)
            .gain(0.2)
            .filter(Mode::Low, 420.0, 420.0, 1.0),
        Part::new(Source::Sine, 655.0)
            .start(4.3)
            .sweep(792.0)
            .env(4.8, 4.9, 47.5)
            .gain(0.69),
        Part::new(Source::Sine, 801.0)
            .start(71.6)
            .sweep(1219.0)
            .env(3.6, 0.3, 32.5)
            .gain(0.34),
        Part::new(Source::Sine, 1506.0)
            .start(127.6)
            .sweep(1882.0)
            .env(5.5, 2.2, 27.8)
            .gain(0.33),
        Part::new(Source::Sine, 1137.0)
            .start(173.2)
            .sweep(1328.0)
            .env(3.0, 4.5, 30.0)
            .gain(0.61),
        Part::new(Source::Sine, 1445.0)
            .start(205.8)
            .sweep(1961.0)
            .env(2.8, 7.7, 34.2)
            .gain(0.5),
        Part::new(Source::Sine, 598.0)
            .start(281.3)
            .sweep(740.0)
            .env(3.9, 0.5, 72.3)
            .gain(0.65),
        Part::new(Source::Sine, 602.0)
            .start(330.2)
            .sweep(706.0)
            .env(4.6, 7.4, 39.2)
            .gain(0.38),
        Part::new(Source::Sine, 1541.0)
            .start(392.2)
            .sweep(2170.0)
            .env(2.4, 1.7, 39.6)
            .gain(0.43),
        Part::new(Source::Sine, 495.0)
            .start(431.6)
            .sweep(568.0)
            .env(5.6, 3.0, 56.0)
            .gain(0.69),
        Part::new(Source::Sine, 1542.0)
            .start(469.1)
            .sweep(2081.0)
            .env(4.1, 0.8, 24.3)
            .gain(0.3),
        Part::new(Source::Sine, 1197.0)
            .start(493.2)
            .sweep(1436.0)
            .env(5.7, 4.9, 61.6)
            .gain(0.4),
        Part::new(Source::Sine, 625.0)
            .start(561.9)
            .sweep(855.0)
            .env(2.6, 6.7, 66.1)
            .gain(0.48),
        Part::new(Source::Sine, 685.0)
            .start(628.8)
            .sweep(888.0)
            .env(4.0, 7.0, 31.9)
            .gain(0.64),
        Part::new(Source::Sine, 1842.0)
            .start(664.6)
            .sweep(2527.0)
            .env(5.8, 7.8, 58.8)
            .gain(0.48),
        Part::new(Source::Sine, 507.0)
            .start(735.4)
            .sweep(754.0)
            .env(5.7, 3.9, 34.8)
            .gain(0.8),
        Part::new(Source::Sine, 848.0)
            .start(769.2)
            .sweep(1310.0)
            .env(3.5, 5.7, 69.7)
            .gain(0.7),
        Part::new(Source::Sine, 1154.0)
            .start(791.1)
            .sweep(1641.0)
            .env(6.0, 6.5, 48.0)
            .gain(0.41),
        Part::new(Source::Sine, 877.0)
            .start(874.3)
            .sweep(1287.0)
            .env(3.1, 4.9, 65.2)
            .gain(0.66),
        Part::new(Source::Sine, 1459.0)
            .start(915.9)
            .sweep(2257.0)
            .env(5.5, 1.2, 29.9)
            .gain(0.46),
        Part::new(Source::Sine, 516.0)
            .start(954.9)
            .sweep(730.0)
            .env(5.2, 1.2, 29.5)
            .gain(0.81),
        Part::new(Source::Sine, 1416.0)
            .start(996.4)
            .sweep(1825.0)
            .env(4.7, 4.1, 33.1)
            .gain(0.55),
        Part::new(Source::Sine, 1022.0)
            .start(1076.2)
            .sweep(1409.0)
            .env(2.7, 1.2, 55.5)
            .gain(0.34),
        Part::new(Source::Sine, 1004.0)
            .start(1101.6)
            .sweep(1463.0)
            .env(5.6, 6.5, 75.0)
            .gain(0.55),
        Part::new(Source::Sine, 447.0)
            .start(1160.6)
            .sweep(520.0)
            .env(3.9, 2.7, 61.6)
            .gain(0.57),
        Part::new(Source::Sine, 1113.0)
            .start(1194.6)
            .sweep(1352.0)
            .env(3.4, 4.1, 30.4)
            .gain(0.23),
        Part::new(Source::Sine, 1989.0)
            .start(1243.1)
            .sweep(2485.0)
            .env(3.7, 3.5, 33.2)
            .gain(0.55),
        Part::new(Source::Sine, 1746.0)
            .start(1296.7)
            .sweep(2223.0)
            .env(5.3, 2.9, 36.8)
            .gain(0.52),
        Part::new(Source::Sine, 1030.0)
            .start(1330.7)
            .sweep(1353.0)
            .env(2.1, 0.8, 74.9)
            .gain(0.49),
        Part::new(Source::Sine, 885.0)
            .start(1386.7)
            .sweep(1244.0)
            .env(3.1, 5.3, 53.7)
            .gain(0.32),
        Part::new(Source::Sine, 888.0)
            .start(1452.7)
            .sweep(1300.0)
            .env(3.0, 4.0, 30.3)
            .gain(0.42),
        Part::new(Source::Sine, 712.0)
            .start(1508.4)
            .sweep(871.0)
            .env(4.1, 7.5, 36.2)
            .gain(0.59),
        Part::new(Source::Sine, 778.0)
            .start(1571.3)
            .sweep(910.0)
            .env(4.8, 4.1, 63.1)
            .gain(0.36),
        Part::new(Source::Sine, 2088.0)
            .start(1580.0)
            .sweep(2836.0)
            .env(4.2, 3.0, 58.8)
            .gain(0.31),
        Part::new(Source::Sine, 1078.0)
            .start(1643.4)
            .sweep(1488.0)
            .env(5.2, 1.8, 56.5)
            .gain(0.43),
        Part::new(Source::Sine, 521.0)
            .start(1689.5)
            .sweep(646.0)
            .env(4.2, 0.3, 57.9)
            .gain(0.77),
        Part::new(Source::Sine, 1259.0)
            .start(1782.3)
            .sweep(1712.0)
            .env(2.1, 2.0, 33.5)
            .gain(0.25),
        Part::new(Source::Sine, 1182.0)
            .start(1824.2)
            .sweep(1328.0)
            .env(3.8, 1.9, 26.7)
            .gain(0.41),
        Part::new(Source::Sine, 744.0)
            .start(1847.0)
            .sweep(1119.0)
            .env(4.0, 1.2, 24.2)
            .gain(0.28),
        Part::new(Source::Sine, 1077.0)
            .start(1892.4)
            .sweep(1519.0)
            .env(5.7, 0.4, 61.8)
            .gain(0.55),
        Part::new(Source::Sine, 1619.0)
            .start(1934.9)
            .sweep(2322.0)
            .env(5.4, 5.9, 34.1)
            .gain(0.59),
        Part::new(Source::Sine, 557.0)
            .start(1982.1)
            .sweep(742.0)
            .env(3.6, 8.0, 47.6)
            .gain(0.27),
        Part::new(Source::Sine, 2072.0)
            .start(2073.5)
            .sweep(2621.0)
            .env(3.0, 2.2, 36.4)
            .gain(0.4),
        Part::new(Source::Sine, 1226.0)
            .start(2092.3)
            .sweep(1586.0)
            .env(5.7, 4.1, 52.7)
            .gain(0.24),
        Part::new(Source::Sine, 1053.0)
            .start(2129.6)
            .sweep(1460.0)
            .env(5.4, 4.0, 64.4)
            .gain(0.51),
        Part::new(Source::Sine, 1194.0)
            .start(2186.4)
            .sweep(1473.0)
            .env(5.5, 0.9, 54.4)
            .gain(0.47),
        Part::new(Source::Sine, 710.0)
            .start(2254.2)
            .sweep(935.0)
            .env(5.3, 5.9, 62.6)
            .gain(0.55),
        Part::new(Source::Sine, 1794.0)
            .start(2290.5)
            .sweep(2095.0)
            .env(3.1, 7.6, 58.2)
            .gain(0.54),
        Part::new(Source::Sine, 1680.0)
            .start(2318.4)
            .sweep(2532.0)
            .env(2.8, 7.4, 69.4)
            .gain(0.34),
        Part::new(Source::Sine, 645.0)
            .start(2372.1)
            .sweep(743.0)
            .env(3.4, 2.6, 61.6)
            .gain(0.71),
        Part::new(Source::Sine, 631.0)
            .start(2427.7)
            .sweep(746.0)
            .env(2.6, 3.2, 50.6)
            .gain(0.56),
        Part::new(Source::Sine, 521.0)
            .start(2457.7)
            .sweep(735.0)
            .env(2.3, 5.5, 69.9)
            .gain(0.43),
        Part::new(Source::Sine, 2250.0)
            .start(2519.8)
            .sweep(3418.0)
            .env(2.3, 0.6, 68.7)
            .gain(0.41),
        Part::new(Source::Sine, 598.0)
            .start(2601.4)
            .sweep(825.0)
            .env(5.3, 1.8, 51.1)
            .gain(0.8),
        Part::new(Source::Sine, 696.0)
            .start(2648.4)
            .sweep(811.0)
            .env(4.6, 6.7, 33.1)
            .gain(0.5),
        Part::new(Source::Sine, 765.0)
            .start(2684.0)
            .sweep(1094.0)
            .env(3.9, 3.4, 53.8)
            .gain(0.46),
        Part::new(Source::Sine, 1479.0)
            .start(2730.0)
            .sweep(2172.0)
            .env(4.9, 1.8, 61.3)
            .gain(0.47),
        Part::new(Source::Sine, 1686.0)
            .start(2775.5)
            .sweep(2037.0)
            .env(2.2, 0.3, 74.2)
            .gain(0.48),
        Part::new(Source::Sine, 1286.0)
            .start(2864.0)
            .sweep(1534.0)
            .env(3.2, 7.2, 40.3)
            .gain(0.54),
        Part::new(Source::Sine, 1299.0)
            .start(2869.4)
            .sweep(1659.0)
            .env(4.0, 5.2, 53.8)
            .gain(0.57),
        Part::new(Source::Sine, 541.0)
            .start(2938.0)
            .sweep(730.0)
            .env(3.7, 1.8, 30.9)
            .gain(0.7),
        Part::new(Source::Sine, 657.0)
            .start(2993.6)
            .sweep(980.0)
            .env(5.8, 0.7, 53.8)
            .gain(0.54),
        Part::new(Source::Sine, 1578.0)
            .start(3046.2)
            .sweep(2174.0)
            .env(5.9, 0.3, 59.1)
            .gain(0.47),
        Part::new(Source::Sine, 1192.0)
            .start(3061.3)
            .sweep(1573.0)
            .env(2.4, 6.6, 57.1)
            .gain(0.6),
        Part::new(Source::Sine, 1144.0)
            .start(3117.2)
            .sweep(1340.0)
            .env(3.8, 5.9, 58.9)
            .gain(0.34),
        Part::new(Source::Noise, 0.0)
            .start(169.3)
            .env(7.7, 10.0, 114.2)
            .gain(0.54)
            .filter(Mode::Band, 1476.0, 886.0, 0.6),
        Part::new(Source::Noise, 0.0)
            .start(295.5)
            .env(9.1, 9.8, 89.0)
            .gain(0.47)
            .filter(Mode::Band, 2708.0, 1797.0, 0.6),
        Part::new(Source::Noise, 0.0)
            .start(434.5)
            .env(4.3, 10.5, 116.3)
            .gain(0.33)
            .filter(Mode::Band, 2889.0, 1844.0, 0.6),
        Part::new(Source::Noise, 0.0)
            .start(590.1)
            .env(6.3, 4.2, 85.2)
            .gain(0.36)
            .filter(Mode::Band, 2889.0, 2420.0, 0.6),
        Part::new(Source::Noise, 0.0)
            .start(896.7)
            .env(6.8, 13.6, 104.2)
            .gain(0.35)
            .filter(Mode::Band, 2845.0, 2027.0, 0.6),
        Part::new(Source::Noise, 0.0)
            .start(1103.1)
            .env(9.7, 10.1, 113.7)
            .gain(0.43)
            .filter(Mode::Band, 2774.0, 2019.0, 0.6),
        Part::new(Source::Noise, 0.0)
            .start(1334.6)
            .env(5.3, 14.9, 96.4)
            .gain(0.36)
            .filter(Mode::Band, 2402.0, 1755.0, 0.6),
        Part::new(Source::Noise, 0.0)
            .start(1542.8)
            .env(6.2, 7.2, 70.4)
            .gain(0.38)
            .filter(Mode::Band, 1984.0, 1241.0, 0.6),
        Part::new(Source::Noise, 0.0)
            .start(1647.1)
            .env(8.9, 11.5, 114.3)
            .gain(0.41)
            .filter(Mode::Band, 1444.0, 977.0, 0.6),
        Part::new(Source::Noise, 0.0)
            .start(1898.5)
            .env(9.6, 2.4, 86.0)
            .gain(0.51)
            .filter(Mode::Band, 2290.0, 1850.0, 0.6),
        Part::new(Source::Noise, 0.0)
            .start(2114.4)
            .env(10.0, 1.0, 70.2)
            .gain(0.42)
            .filter(Mode::Band, 1595.0, 1316.0, 0.6),
        Part::new(Source::Noise, 0.0)
            .start(2325.1)
            .env(4.4, 1.2, 87.2)
            .gain(0.47)
            .filter(Mode::Band, 2162.0, 1580.0, 0.6),
        Part::new(Source::Noise, 0.0)
            .start(2421.7)
            .env(5.2, 11.8, 77.1)
            .gain(0.44)
            .filter(Mode::Band, 1415.0, 982.0, 0.6),
        Part::new(Source::Noise, 0.0)
            .start(2607.3)
            .env(7.1, 6.6, 113.5)
            .gain(0.46)
            .filter(Mode::Band, 2298.0, 1896.0, 0.6),
        Part::new(Source::Noise, 0.0)
            .start(2817.1)
            .env(4.9, 5.1, 84.8)
            .gain(0.38)
            .filter(Mode::Band, 2878.0, 2312.0, 0.6),
        Part::new(Source::Noise, 0.0)
            .start(2985.9)
            .env(4.3, 14.6, 115.2)
            .gain(0.59)
            .filter(Mode::Band, 2383.0, 1499.0, 0.6),
    ],
);

pub(super) const MURMUR: Patch = air_loop(
    "murmur",
    0.4,
    2,
    35_611,
    Fold::Power,
    &[
        Part::new(Source::Noise, 0.0)
            .gain(0.34)
            .filter(Mode::Band, 430.0, 430.0, 0.7),
        Part::new(Source::Noise, 0.0)
            .gain(0.12)
            .filter(Mode::Band, 900.0, 900.0, 0.8),
        Part::new(Source::Noise, 0.0)
            .start(48.4)
            .env(70.5, 40.0, 229.6)
            .gain(0.4)
            .filter(Mode::Band, 714.0, 1072.0, 0.42),
        Part::new(Source::Noise, 0.0)
            .start(89.9)
            .env(85.4, 31.0, 230.6)
            .gain(0.39)
            .filter(Mode::Band, 409.0, 570.0, 0.39),
        Part::new(Source::Noise, 0.0)
            .start(143.4)
            .env(102.4, 51.8, 157.2)
            .gain(0.35)
            .filter(Mode::Band, 474.0, 423.0, 0.34),
        Part::new(Source::Noise, 0.0)
            .start(206.0)
            .env(93.6, 109.7, 195.3)
            .gain(0.54)
            .filter(Mode::Band, 594.0, 950.0, 0.35),
        Part::new(Source::Noise, 0.0)
            .start(230.0)
            .env(84.4, 33.7, 184.2)
            .gain(0.55)
            .filter(Mode::Band, 1110.0, 827.0, 0.28),
        Part::new(Source::Noise, 0.0)
            .start(316.7)
            .env(106.8, 71.7, 207.1)
            .gain(0.6)
            .filter(Mode::Band, 479.0, 432.0, 0.3),
        Part::new(Source::Noise, 0.0)
            .start(341.1)
            .env(115.5, 105.6, 175.8)
            .gain(0.43)
            .filter(Mode::Band, 633.0, 403.0, 0.29),
        Part::new(Source::Noise, 0.0)
            .start(398.2)
            .env(62.7, 111.0, 140.5)
            .gain(0.38)
            .filter(Mode::Band, 744.0, 1190.0, 0.39),
        Part::new(Source::Noise, 0.0)
            .start(454.9)
            .env(113.1, 61.4, 177.5)
            .gain(0.44)
            .filter(Mode::Band, 477.0, 440.0, 0.39),
        Part::new(Source::Noise, 0.0)
            .start(497.9)
            .env(85.0, 98.7, 200.5)
            .gain(0.46)
            .filter(Mode::Band, 1148.0, 749.0, 0.35),
        Part::new(Source::Noise, 0.0)
            .start(591.2)
            .env(78.9, 34.2, 182.9)
            .gain(0.53)
            .filter(Mode::Band, 489.0, 963.0, 0.34),
        Part::new(Source::Noise, 0.0)
            .start(592.1)
            .env(111.3, 38.5, 222.5)
            .gain(0.48)
            .filter(Mode::Band, 539.0, 822.0, 0.4),
        Part::new(Source::Noise, 0.0)
            .start(665.5)
            .env(73.9, 103.9, 216.5)
            .gain(0.62)
            .filter(Mode::Band, 554.0, 1042.0, 0.3),
        Part::new(Source::Noise, 0.0)
            .start(722.0)
            .env(113.4, 57.3, 230.4)
            .gain(0.59)
            .filter(Mode::Band, 599.0, 919.0, 0.37),
        Part::new(Source::Noise, 0.0)
            .start(763.0)
            .env(74.3, 87.9, 182.4)
            .gain(0.57)
            .filter(Mode::Band, 1337.0, 928.0, 0.36),
        Part::new(Source::Noise, 0.0)
            .start(802.1)
            .env(99.4, 94.6, 227.4)
            .gain(0.53)
            .filter(Mode::Band, 401.0, 618.0, 0.29),
        Part::new(Source::Noise, 0.0)
            .start(911.4)
            .env(96.3, 52.5, 158.8)
            .gain(0.43)
            .filter(Mode::Band, 929.0, 609.0, 0.32),
        Part::new(Source::Noise, 0.0)
            .start(905.3)
            .env(98.7, 101.0, 205.3)
            .gain(0.35)
            .filter(Mode::Band, 654.0, 958.0, 0.41),
        Part::new(Source::Noise, 0.0)
            .start(1034.7)
            .env(83.0, 91.6, 132.0)
            .gain(0.45)
            .filter(Mode::Band, 348.0, 610.0, 0.29),
        Part::new(Source::Noise, 0.0)
            .start(1073.3)
            .env(61.0, 75.6, 186.9)
            .gain(0.48)
            .filter(Mode::Band, 488.0, 442.0, 0.39),
        Part::new(Source::Noise, 0.0)
            .start(1093.4)
            .env(115.1, 84.8, 145.8)
            .gain(0.46)
            .filter(Mode::Band, 751.0, 1157.0, 0.4),
        Part::new(Source::Noise, 0.0)
            .start(1175.8)
            .env(73.4, 54.4, 220.9)
            .gain(0.47)
            .filter(Mode::Band, 1350.0, 893.0, 0.36),
        Part::new(Source::Noise, 0.0)
            .start(1164.8)
            .env(85.7, 101.6, 236.8)
            .gain(0.37)
            .filter(Mode::Band, 862.0, 566.0, 0.38),
        Part::new(Source::Noise, 0.0)
            .start(1271.6)
            .env(101.6, 97.7, 157.9)
            .gain(0.48)
            .filter(Mode::Band, 496.0, 956.0, 0.39),
        Part::new(Source::Noise, 0.0)
            .start(1289.0)
            .env(117.4, 108.2, 234.6)
            .gain(0.64)
            .filter(Mode::Band, 402.0, 602.0, 0.36),
        Part::new(Source::Noise, 0.0)
            .start(1395.1)
            .env(93.7, 39.7, 158.1)
            .gain(0.57)
            .filter(Mode::Band, 395.0, 615.0, 0.37),
        Part::new(Source::Noise, 0.0)
            .start(1391.7)
            .env(105.9, 98.7, 234.6)
            .gain(0.53)
            .filter(Mode::Band, 643.0, 1055.0, 0.38),
        Part::new(Source::Noise, 0.0)
            .start(1491.8)
            .env(113.3, 79.8, 133.6)
            .gain(0.38)
            .filter(Mode::Band, 469.0, 419.0, 0.38),
        Part::new(Source::Noise, 0.0)
            .start(1537.2)
            .env(108.5, 110.6, 171.5)
            .gain(0.42)
            .filter(Mode::Band, 590.0, 1004.0, 0.33),
        Part::new(Source::Noise, 0.0)
            .start(1617.0)
            .env(81.0, 50.0, 174.2)
            .gain(0.41)
            .filter(Mode::Band, 604.0, 427.0, 0.4),
        Part::new(Source::Noise, 0.0)
            .start(1636.7)
            .env(71.9, 100.4, 201.9)
            .gain(0.5)
            .filter(Mode::Band, 533.0, 929.0, 0.28),
        Part::new(Source::Noise, 0.0)
            .start(1661.6)
            .env(90.3, 112.6, 216.8)
            .gain(0.47)
            .filter(Mode::Band, 556.0, 832.0, 0.41),
        Part::new(Source::Noise, 0.0)
            .start(1736.8)
            .env(102.8, 117.8, 171.0)
            .gain(0.41)
            .filter(Mode::Band, 807.0, 804.0, 0.41),
        Part::new(Source::Noise, 0.0)
            .start(1751.2)
            .env(104.1, 106.8, 204.9)
            .gain(0.63)
            .filter(Mode::Band, 1417.0, 897.0, 0.38),
        Part::new(Source::Noise, 0.0)
            .start(1895.2)
            .env(109.5, 33.1, 121.2)
            .gain(0.55)
            .filter(Mode::Band, 485.0, 439.0, 0.41),
        Part::new(Source::Noise, 0.0)
            .start(1949.0)
            .env(67.6, 67.2, 140.5)
            .gain(0.36)
            .filter(Mode::Band, 758.0, 1136.0, 0.32),
        Part::new(Source::Noise, 0.0)
            .start(1948.9)
            .env(89.9, 78.0, 213.0)
            .gain(0.37)
            .filter(Mode::Band, 916.0, 534.0, 0.28),
        Part::new(Source::Noise, 0.0)
            .start(1986.4)
            .env(71.3, 83.9, 238.1)
            .gain(0.39)
            .filter(Mode::Band, 596.0, 922.0, 0.34),
        Part::new(Source::Noise, 0.0)
            .start(2149.6)
            .env(100.6, 40.7, 134.6)
            .gain(0.6)
            .filter(Mode::Band, 877.0, 826.0, 0.28),
        Part::new(Source::Noise, 0.0)
            .start(2171.1)
            .env(70.5, 55.3, 134.3)
            .gain(0.55)
            .filter(Mode::Band, 507.0, 875.0, 0.36),
        Part::new(Source::Noise, 0.0)
            .start(2242.7)
            .env(70.0, 47.2, 175.9)
            .gain(0.58)
            .filter(Mode::Band, 468.0, 466.0, 0.4),
        Part::new(Source::Noise, 0.0)
            .start(2182.6)
            .env(76.1, 114.1, 221.1)
            .gain(0.41)
            .filter(Mode::Band, 596.0, 408.0, 0.29),
        Part::new(Source::Noise, 0.0)
            .start(2253.4)
            .env(118.9, 78.2, 200.2)
            .gain(0.53)
            .filter(Mode::Band, 1048.0, 773.0, 0.29),
        Part::new(Source::Noise, 0.0)
            .start(2321.9)
            .env(107.7, 73.3, 218.7)
            .gain(0.38)
            .filter(Mode::Band, 562.0, 371.0, 0.37),
        Part::new(Source::Noise, 0.0)
            .start(2414.6)
            .env(62.3, 44.2, 198.5)
            .gain(0.46)
            .filter(Mode::Band, 376.0, 598.0, 0.29),
        Part::new(Source::Noise, 0.0)
            .start(2442.8)
            .env(81.0, 111.8, 163.0)
            .gain(0.49)
            .filter(Mode::Band, 1284.0, 927.0, 0.32),
        Part::new(Source::Noise, 0.0)
            .start(2498.5)
            .env(115.9, 31.8, 194.7)
            .gain(0.55)
            .filter(Mode::Band, 485.0, 926.0, 0.39),
        Part::new(Source::Noise, 0.0)
            .start(2580.0)
            .env(70.0, 65.2, 202.4)
            .gain(0.49)
            .filter(Mode::Band, 584.0, 920.0, 0.41),
        Part::new(Source::Noise, 0.0)
            .start(2583.2)
            .env(107.1, 82.3, 198.5)
            .gain(0.42)
            .filter(Mode::Band, 469.0, 470.0, 0.33),
        Part::new(Source::Noise, 0.0)
            .start(2576.6)
            .env(106.9, 117.3, 209.5)
            .gain(0.54)
            .filter(Mode::Band, 526.0, 899.0, 0.3),
        Part::new(Source::Noise, 0.0)
            .start(2727.7)
            .env(115.0, 40.3, 179.0)
            .gain(0.55)
            .filter(Mode::Band, 452.0, 482.0, 0.29),
        Part::new(Source::Noise, 0.0)
            .start(2804.6)
            .env(115.2, 53.8, 162.6)
            .gain(0.4)
            .filter(Mode::Band, 373.0, 624.0, 0.36),
        Part::new(Source::Noise, 0.0)
            .start(2904.0)
            .env(75.1, 53.2, 163.2)
            .gain(0.44)
            .filter(Mode::Band, 866.0, 845.0, 0.36),
        Part::new(Source::Noise, 0.0)
            .start(2918.8)
            .env(73.3, 30.2, 202.2)
            .gain(0.39)
            .filter(Mode::Band, 480.0, 971.0, 0.31),
        Part::new(Source::Noise, 0.0)
            .start(2992.4)
            .env(62.5, 98.2, 132.8)
            .gain(0.58)
            .filter(Mode::Band, 510.0, 820.0, 0.41),
        Part::new(Source::Noise, 0.0)
            .start(3038.1)
            .env(95.6, 94.0, 133.9)
            .gain(0.51)
            .filter(Mode::Band, 669.0, 409.0, 0.37),
        Part::new(Source::Noise, 0.0)
            .start(3094.7)
            .env(74.0, 48.6, 202.6)
            .gain(0.57)
            .filter(Mode::Band, 1223.0, 767.0, 0.28),
        Part::new(Source::Noise, 0.0)
            .start(3138.4)
            .env(83.1, 105.5, 142.6)
            .gain(0.59)
            .filter(Mode::Band, 1216.0, 981.0, 0.33),
        Part::new(Source::Noise, 0.0)
            .start(3205.8)
            .env(88.8, 79.9, 148.0)
            .gain(0.38)
            .filter(Mode::Band, 568.0, 868.0, 0.37),
        Part::new(Source::Noise, 0.0)
            .start(3208.8)
            .env(73.6, 55.8, 211.3)
            .gain(0.47)
            .filter(Mode::Band, 1180.0, 944.0, 0.35),
    ],
);

pub(super) const DRONE: Patch = air_loop(
    "drone",
    0.5,
    4,
    11_025,
    Fold::Line,
    &[
        Part::new(Source::Saw, 55.0).filter(Mode::Low, 200.0, 200.0, 0.9),
        Part::new(Source::Saw, 55.5).filter(Mode::Low, 200.0, 200.0, 0.9),
        Part::new(Source::Saw, 110.0)
            .gain(0.5)
            .filter(Mode::Low, 200.0, 200.0, 0.9),
    ],
);

pub(super) const HOWL: Patch = air_loop(
    "howl",
    0.4,
    4,
    14_277,
    Fold::Power,
    &[
        Part::new(Source::Noise, 0.0).filter(Mode::Band, 392.0, 392.0, 0.12),
        Part::new(Source::Noise, 0.0)
            .gain(0.45)
            .filter(Mode::Band, 587.0, 587.0, 0.16),
        Part::new(Source::Noise, 0.0)
            .gain(0.05)
            .filter(Mode::Low, 300.0, 300.0, 1.0),
    ],
);

pub(super) const BELL: Patch = air_one(
    "bell",
    0.8,
    4,
    &[
        Part::new(Source::Sine, 146.83)
            .env(18.0, 40.0, 2540.0)
            .gain(0.42),
        Part::new(Source::Sine, 147.25)
            .env(18.0, 40.0, 2300.0)
            .gain(0.2),
        Part::new(Source::Sine, 293.66).env(2.0, 12.0, 2100.0),
        Part::new(Source::Sine, 294.4)
            .env(2.0, 12.0, 1900.0)
            .gain(0.45),
        Part::new(Source::Sine, 349.23)
            .env(2.0, 8.0, 1500.0)
            .gain(0.62),
        Part::new(Source::Sine, 440.0)
            .env(2.0, 6.0, 1100.0)
            .gain(0.3),
        Part::new(Source::Sine, 587.33)
            .env(1.0, 6.0, 1250.0)
            .gain(0.75),
        Part::new(Source::Sine, 880.0)
            .env(1.0, 4.0, 520.0)
            .gain(0.34),
        Part::new(Source::Sine, 1174.66)
            .env(1.0, 3.0, 330.0)
            .gain(0.26),
        Part::new(Source::Sine, 1567.98)
            .env(0.5, 2.0, 190.0)
            .gain(0.15),
        Part::new(Source::Sine, 1975.53)
            .env(0.5, 2.0, 120.0)
            .gain(0.1),
        Part::new(Source::Noise, 0.0)
            .env(0.5, 2.0, 28.0)
            .gain(0.3)
            .filter(Mode::Band, 900.0, 900.0, 0.5),
    ],
);

pub(super) const ANVIL: Patch = air_one(
    "anvil",
    1.0,
    1,
    &[
        Part::new(Source::Sine, 2480.0)
            .env(0.5, 3.0, 370.0)
            .gain(0.55),
        Part::new(Source::Sine, 3920.0)
            .env(0.5, 2.0, 150.0)
            .gain(0.3),
        Part::new(Source::Sine, 5870.0)
            .env(0.5, 1.0, 60.0)
            .gain(0.16),
        Part::new(Source::Sine, 230.0)
            .sweep(150.0)
            .env(1.0, 6.0, 55.0)
            .gain(0.5),
        Part::new(Source::Noise, 0.0)
            .env(0.5, 1.5, 9.0)
            .gain(0.55)
            .filter(Mode::High, 3000.0, 3000.0, 1.0),
        Part::new(Source::Noise, 0.0)
            .env(0.5, 3.0, 40.0)
            .gain(0.35)
            .filter(Mode::Low, 1500.0, 500.0, 0.9),
    ],
);

pub(super) const SLOSH: Patch = air_one(
    "slosh",
    0.5,
    2,
    &[
        Part::new(Source::Noise, 0.0)
            .env(55.0, 35.0, 190.0)
            .filter(Mode::Low, 950.0, 480.0, 0.9),
        Part::new(Source::Noise, 0.0)
            .env(25.0, 20.0, 130.0)
            .gain(0.55)
            .filter(Mode::Band, 1500.0, 750.0, 0.6),
    ],
);

pub(super) const CREAK: Patch = air_one(
    "creak",
    0.35,
    2,
    &[
        Part::new(Source::Saw, 86.0)
            .sweep(99.0)
            .vibrato(11.0, 0.05)
            .env(60.0, 110.0, 210.0)
            .filter(Mode::Band, 760.0, 820.0, 0.3),
        Part::new(Source::Saw, 172.0)
            .sweep(196.0)
            .vibrato(11.0, 0.05)
            .env(70.0, 90.0, 180.0)
            .gain(0.5)
            .filter(Mode::Band, 1180.0, 1260.0, 0.3),
    ],
);

pub(super) const CHIRP: Patch = air_one(
    "chirp",
    0.3,
    1,
    &[Part::new(Source::Sine, 3100.0)
        .sweep(4300.0)
        .vibrato(28.0, 0.04)
        .env(8.0, 20.0, 50.0)],
);

pub(super) const PIPE: Patch = air_one(
    "pipe",
    0.3,
    1,
    &[
        Part::new(Source::Sine, 2350.0)
            .sweep(1750.0)
            .vibrato(6.0, 0.01)
            .env(30.0, 50.0, 120.0),
        Part::new(Source::Sine, 4700.0)
            .sweep(3500.0)
            .vibrato(6.0, 0.01)
            .env(30.0, 40.0, 100.0)
            .gain(0.08),
    ],
);

pub(super) const EMBER: Patch = air_one(
    "ember",
    1.0,
    1,
    &[
        Part::new(Source::Noise, 0.0)
            .env(0.5, 0.5, 9.0)
            .filter(Mode::High, 2600.0, 2600.0, 0.7),
        Part::new(Source::Noise, 0.0)
            .env(0.5, 1.0, 22.0)
            .gain(0.5)
            .filter(Mode::Band, 900.0, 900.0, 0.5),
    ],
);

/// Air voices: the mixer's slots for the air's loops, beside its 32 voices and never taken
/// by a cue (SOUND.md 4).
pub const SLOTS: usize = 16;
/// A slot's gains and pitch reach a newly told value in a straight line over this.
pub const RAMP_SECS: f32 = 0.1;
/// An air one-shot starts only while this many of the 32 voices are free...
pub const CUE_RESERVE: usize = 8;
/// ...and at most this many in a frame, after the game's own cues.
pub const CUES_A_FRAME: usize = 2;
/// A place's air comes in over this depth inside its box (units: 16 m), unless the box says
/// its own (`ambience_band`).
pub const AREA_BAND: f32 = 512.0;
/// Units a metre (a thing's reach is in metres).
pub const UNITS_PER_M: f32 = 32.0;
/// A `gm_flame` this big or bigger sounds as a fire; a torch's is 1.
pub const FIRE_SIZE: f32 = 1.5;

/// A loop a bed is made of (AIR.md 9.2): its patch, how many seconds its gust follows the
/// wind's, how many octaves its pitch rises for each dB the gust raises its gain, and the
/// voices it plays in: `[left, right, pitch factor, where in the loop it begins (0 to 1)]`.
/// The squares of each ear's gains add up to one, so a kind's gain is each ear's.
#[derive(Clone, Copy, Debug)]
pub struct Bed {
    pub name: &'static str,
    pub patch: Cue,
    pub lag: f32,
    pub bend: f32,
    pub voices: &'static [[f32; 4]],
}

/// The bed loops, in the order a kind's row lists them.
pub const BEDS: usize = 5;

/// Three voices a little apart in speed (one in each ear, one in the middle), so that
/// neither ear hears one voice alone (AIR.md 12.3).
const THREE: [[f32; 4]; 3] = [
    [0.707, 0.0, 1.0, 0.0],
    [0.0, 0.707, 1.03, 0.382],
    [0.707, 0.707, 0.971, 0.764],
];

pub static BED: [Bed; BEDS] = [
    Bed {
        name: "wind",
        patch: Cue::Wind,
        lag: 0.0,
        bend: 0.012,
        voices: &[[0.988, 0.152, 1.0, 0.0], [0.152, 0.988, 1.03, 0.382]],
    },
    Bed {
        name: "leaves",
        patch: Cue::Leaves,
        lag: 0.4,
        bend: 0.004,
        voices: &THREE,
    },
    Bed {
        name: "murmur",
        patch: Cue::Murmur,
        lag: 3.0,
        bend: 0.0,
        voices: &THREE,
    },
    Bed {
        name: "drone",
        patch: Cue::Drone,
        lag: 0.0,
        bend: 0.0,
        voices: &[[1.0, 1.0, 1.0, 0.0]],
    },
    Bed {
        name: "howl",
        patch: Cue::Howl,
        lag: 0.0,
        bend: 0.02,
        voices: &[[0.966, 0.259, 1.0, 0.0], [0.259, 0.966, 1.0, 0.382]],
    },
];

/// The voices every bed loop at once would take: what a place of every loop needs.
pub const BED_VOICES: usize = 11;

/// A loop of a kind: `[gain, pitch, the gust's swing in dB]`; the gain is each ear's.
pub type Layer = [f32; 3];

/// A kind of air (AIR.md 2): for each bed loop, in [`BED`]'s order (wind, leaves, murmur,
/// drone, howl), the layer it plays, if any. The gains were reckoned by the composer from the
/// loudness each kind asks for (the comment, in LUFS before the master gain).
#[derive(Clone, Copy, Debug)]
pub struct Kind {
    pub name: &'static str,
    pub beds: [Option<Layer>; BEDS],
}

const fn kind(name: &'static str, beds: [Option<Layer>; BEDS]) -> Kind {
    Kind { name, beds }
}

pub const KINDS: usize = 18;

pub static KIND: [Kind; KINDS] = [
    // Today's three names, at today's levels: wind as the game has it (the arena, any map
    // that says it), -28.4 LUFS; the crowd (the town map says `murmur,wind`), -30.4; the
    // dungeon's air, -27.8.
    kind("wind", [Some([0.2555, 1.0, 6.0]), None, None, None, None]),
    kind("murmur", [None, None, Some([0.3301, 1.0, 2.0]), None, None]),
    kind("drone", [None, None, None, Some([0.265, 1.0, 2.0]), None]),
    // A sheltered valley floor, a lake side: low wind, leaves far off; -33.4.
    kind(
        "vale",
        [
            Some([0.1326, 0.9, 4.0]),
            Some([0.1213, 1.0, 4.0]),
            None,
            None,
            None,
        ],
    ),
    // Flat open fields by the sea: a steadier wind in grass; -31.5.
    kind(
        "plain",
        [
            Some([0.1652, 1.0, 4.0]),
            Some([0.155, 0.8, 4.0]),
            None,
            None,
            None,
        ],
    ),
    // An open upland: wind, strong and gusting, heather hissing, a moan in it; -28.9.
    kind(
        "moor",
        [
            Some([0.201, 1.3, 7.0]),
            Some([0.159, 1.35, 7.0]),
            None,
            None,
            Some([0.0907, 1.0, 7.0]),
        ],
    ),
    // Bare cut hills: wind over rock, thin pines; -31.0.
    kind(
        "stone",
        [
            Some([0.1686, 1.1, 5.5]),
            Some([0.1266, 1.3, 4.0]),
            None,
            None,
            Some([0.0748, 0.9, 5.5]),
        ],
    ),
    // Under trees: leaves, and the wind dark above them; -30.8.
    kind(
        "wood",
        [
            Some([0.103, 0.72, 3.0]),
            Some([0.297, 1.0, 5.5]),
            None,
            None,
            None,
        ],
    ),
    // Flat wet ground: a steady wind and reeds; -30.4.
    kind(
        "marsh",
        [
            Some([0.1663, 1.05, 3.0]),
            Some([0.2559, 0.62, 4.5]),
            None,
            None,
            None,
        ],
    ),
    // High ground over the sea: a sea wind in grass; -29.7.
    kind(
        "coast",
        [
            Some([0.1984, 1.2, 5.5]),
            Some([0.1511, 0.8, 5.5]),
            None,
            None,
            Some([0.0657, 1.2, 5.5]),
        ],
    ),
    // Among houses: the wind kept off, people somewhere near; -33.2.
    kind(
        "town",
        [
            Some([0.092, 0.75, 2.5]),
            None,
            Some([0.1944, 1.0, 2.0]),
            None,
            None,
        ],
    ),
    // A crowd: a market, a square, a harbour's quay; -30.0.
    kind(
        "market",
        [
            Some([0.0731, 0.75, 2.5]),
            None,
            Some([0.3264, 1.0, 2.0]),
            None,
            None,
        ],
    ),
    // Trees in rows, terraces, a farm's yard: wind and leaves, half and half; -32.2.
    kind(
        "orchard",
        [
            Some([0.1252, 0.9, 4.0]),
            Some([0.2037, 1.0, 4.0]),
            None,
            None,
            None,
        ],
    ),
    // Inside high walls under the sky: a court, a cloister's garth; -37.2.
    kind(
        "court",
        [
            Some([0.0863, 0.8, 2.5]),
            Some([0.0874, 1.0, 2.5]),
            None,
            None,
            None,
        ],
    ),
    // Inside stone: a church, a gate's passage, a tunnel's mouth; -42.2.
    kind(
        "hall",
        [
            Some([0.0515, 0.5, 0.0]),
            None,
            None,
            Some([0.0238, 1.335, 0.0]),
            None,
        ],
    ),
    // Between rock walls: the wind funnelled, moaning; -28.9.
    kind(
        "gorge",
        [
            Some([0.1762, 1.45, 7.0]),
            None,
            None,
            None,
            Some([0.2018, 1.1, 7.0]),
        ],
    ),
    // An open pit: gusts dropping into it; -30.7.
    kind(
        "pit",
        [
            Some([0.1615, 1.2, 7.0]),
            None,
            None,
            None,
            Some([0.1363, 0.9, 7.0]),
        ],
    ),
    // A gap in a ridge: the wind at its fullest; -28.5.
    kind(
        "pass",
        [
            Some([0.2141, 1.35, 7.0]),
            Some([0.1062, 1.35, 7.0]),
            None,
            None,
            Some([0.1281, 1.0, 7.0]),
        ],
    ),
];

/// The kind of this name, by its place in [`KIND`].
pub fn kind_named(name: &str) -> Option<usize> {
    KIND.iter().position(|k| k.name == name)
}

/// The gust's waves (AIR.md 9.3): `(period in seconds, weight)`, the weights adding up to one.
pub const GUST: [(f64, f64); 2] = [(7.0, 0.65), (2.6, 0.35)];

/// A wave's value at a knot, -1 to 1: FNV-1a (32 bits) over the knot's number as four bytes,
/// the low one first, and then the wave's number as one byte.
fn knot(k: i64, wave: u8) -> f64 {
    let mut h: u32 = 0x811c_9dc5;
    for b in (k as u32).to_le_bytes().into_iter().chain([wave]) {
        h ^= u32::from(b);
        h = h.wrapping_mul(0x0100_0193);
    }
    f64::from(h) / 4_294_967_295.0 * 2.0 - 1.0
}

/// The wind's slow movement at `t` seconds of the client's clock, -1 to 1, one for all the
/// air (AIR.md 9.3): for each wave a value at every whole multiple of its period, eased from
/// one to the next by half a cosine. It never comes round.
pub fn gust(t: f64) -> f64 {
    let mut g = 0.0;
    for (i, (period, weight)) in GUST.iter().enumerate() {
        let x = t / period;
        let k = x.floor();
        let s = (1.0 - (std::f64::consts::PI * (x - k)).cos()) / 2.0;
        let k = k as i64;
        g += weight * (knot(k, i as u8) * (1.0 - s) + knot(k + 1, i as u8) * s);
    }
    g
}

/// A thing's gain at `d_m` metres (AIR.md 6): half its own at its reach, nothing beyond
/// eight times it, the last quarter of that distance fading to nothing.
pub fn falloff(d_m: f32, reach_m: f32) -> f32 {
    let far = 8.0 * reach_m;
    if d_m >= far {
        return 0.0;
    }
    reach_m / (reach_m + d_m) * ((far - d_m) / (0.25 * far)).min(1.0)
}

/// How a thing's one-shots come (AIR.md 6.8).
#[derive(Clone, Copy, Debug)]
pub enum Shots {
    /// A fire's pops: at random, `per_s` a second, each pitched between the two and at a gain
    /// times a draw of 0.3 to 1, squared.
    Pops {
        patch: Cue,
        gain: f32,
        pitch: (f32, f32),
        per_s: f32,
    },
    /// A smith's blows: bouts of `blows` blows `apart_s` apart, then `pause_s` of nothing;
    /// each blow pitched within 3 % and at a gain times 0.7 to 1.
    Bouts {
        patch: Cue,
        gain: f32,
        blows: (u8, u8),
        apart_s: (f32, f32),
        pause_s: (f32, f32),
    },
    /// A mill's wheel (since 2026-12-27): a paddle every `apart_s` give or take 4 %, each
    /// pitched within 6 % and at a gain times 0.8 to 1; with every `paddles`th, from the
    /// first, its axle (`turn_patch`) 0.12 s later, pitched within 8 %.
    Turn {
        patch: Cue,
        gain: f32,
        apart_s: f32,
        paddles: u8,
        turn_patch: Cue,
        turn_gain: f32,
    },
    /// A bell (since 2026-12-27; SOUND.md 3.3, "When a bell rings"): a peal of `strokes`
    /// strokes `apart_s` apart, at every whole `every_s` of the world's clock while it is
    /// heard, and on coming within its reach after `away_s` or more outside it.
    Peal {
        patch: Cue,
        gain: f32,
        pitch: f32,
        apart_s: f32,
        strokes: u8,
        every_s: u32,
        away_s: f32,
    },
}

/// A thing that sounds from where it stands (AIR.md 6): its reach in metres (half as loud
/// there), the loops it plays in air voices (`(patch, gain, pitch)`, the gain at no distance,
/// before the pan), and its one-shots, played as cues that yield.
#[derive(Clone, Copy, Debug)]
pub struct Thing {
    pub name: &'static str,
    pub reach_m: f32,
    pub layers: &'static [(Cue, f32, f32)],
    pub shots: Option<Shots>,
}

/// A campfire, a brazier, a hearth: the flame's flutter (`leaves` low), and pops. At it:
/// -38 LUFS of flutter, -31 its loudest 400 ms with the pops.
pub static FIRE: Thing = Thing {
    name: "fire",
    reach_m: 3.0,
    layers: &[(Cue::Leaves, 0.2578, 0.5)],
    shots: Some(Shots::Pops {
        patch: Cue::Ember,
        gain: 0.9245,
        pitch: (0.6, 1.5),
        per_s: 6.0,
    }),
};

/// A smith at an anvil: -24 LUFS a blow at it.
pub static FORGE: Thing = Thing {
    name: "forge",
    reach_m: 10.0,
    layers: &[],
    shots: Some(Shots::Bouts {
        patch: Cue::Anvil,
        gain: 0.9806,
        blows: (3, 6),
        apart_s: (0.55, 0.8),
        pause_s: (4.0, 14.0),
    }),
};

/// A weir, a fall (AIR.md 6.3): the roar (`wind` high) and two voices of water, -24.9 LUFS
/// at it. Placed by a `gm_sound` of `sound` `falls`.
pub static FALLS: Thing = Thing {
    name: "falls",
    reach_m: 16.0,
    layers: &[
        (Cue::Wind, 0.3921, 2.3),
        (Cue::Water, 0.5121, 0.8),
        (Cue::Water, 0.5093, 0.825),
    ],
    shots: None,
};

/// A mill's wheel turning (AIR.md 6.6): a paddle's slosh every 0.62 s, its axle's creak once
/// a turn of eight; -30 LUFS a paddle at it.
pub static WHEEL: Thing = Thing {
    name: "wheel",
    reach_m: 12.0,
    layers: &[],
    shots: Some(Shots::Turn {
        patch: Cue::Slosh,
        gain: 0.5501,
        apart_s: 0.62,
        paddles: 8,
        turn_patch: Cue::Creak,
        turn_gain: 0.5519,
    }),
};

/// The monastery's bell (AIR.md 6.7): three strokes on D, 2.8 s apart, -20 LUFS a stroke at
/// it; heard to 2.4 km. When it rings is the rule of SOUND.md 3.3.
pub static BELL_THING: Thing = Thing {
    name: "bell",
    reach_m: 300.0,
    layers: &[],
    shots: Some(Shots::Peal {
        patch: Cue::Bell,
        gain: 0.6821,
        pitch: 1.0,
        apart_s: 2.8,
        strokes: 3,
        every_s: 600,
        away_s: 300.0,
    }),
};

/// Running water heard along its banks (AIR.md 6.1): two voices of water 3 % apart, -30.1
/// LUFS at the bank of a stream that runs [`STREAM_FULL`] metres a second; placed along the
/// outline of every running body of a land (a `gm_sound` with a `line`), heard from the
/// loudest point of them all. Its reach is 12 m, heard to 96 m (2026-12-27, SOUND.md 3.3:
/// the composer's 6 m left it level with the valley's bed 10 m from the bank).
pub static STREAM: Thing = Thing {
    name: "stream",
    reach_m: 12.0,
    layers: &[(Cue::Water, 0.4314, 1.0), (Cue::Water, 0.4336, 1.031)],
    shots: None,
};

/// A stream this fast (m/s) is heard at its full gain; a slower one by the square root of its
/// share of it, down to [`STREAM_LEAST`] (SOUND.md 3.3): the Spring's channel (about 2 m/s)
/// in full, the reach by the mill (0.8) 4 dB under it.
pub const STREAM_FULL: f32 = 2.0;
pub const STREAM_LEAST: f32 = 0.4;

/// The gain running water of `speed` metres a second is heard at (0.4 to 1).
pub fn stream_gain(speed: f32) -> f32 {
    (speed.max(0.0) / STREAM_FULL)
        .sqrt()
        .clamp(STREAM_LEAST, 1.0)
}

/// The things a place may name (a `gm_sound`'s `sound`), by name.
pub static THINGS: [&Thing; 6] = [&FIRE, &FORGE, &FALLS, &WHEEL, &BELL_THING, &STREAM];

/// The thing of this name.
pub fn thing_named(name: &str) -> Option<&'static Thing> {
    THINGS.iter().copied().find(|t| t.name == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eighteen_kinds_of_five_loops_and_their_voices() {
        assert_eq!(KIND.len(), 18);
        for (i, k) in KIND.iter().enumerate() {
            assert_eq!(kind_named(k.name), Some(i), "{} is named once", k.name);
            assert!(k.beds.iter().any(Option::is_some), "{}", k.name);
            for [gain, pitch, swing] in k.beds.iter().flatten() {
                assert!((0.0..=0.5).contains(gain), "{}", k.name);
                assert!((0.25..=4.0).contains(pitch), "{}", k.name);
                assert!((0.0..=8.0).contains(swing), "{}", k.name);
            }
        }
        // Today's names are kinds: a map of today still says what it said.
        for old in ["wind", "murmur", "drone"] {
            assert!(kind_named(old).is_some());
        }
        // Each ear of a bed loop's voices adds up to its gain (squares), and every patch is a
        // loop; all of them at once take eleven voices.
        let mut voices = 0;
        for b in &BED {
            assert!(b.patch.is_loop(), "{}", b.name);
            let left: f32 = b.voices.iter().map(|v| v[0] * v[0]).sum();
            let right: f32 = b.voices.iter().map(|v| v[1] * v[1]).sum();
            assert!(
                (left - 1.0).abs() < 0.01 && (right - 1.0).abs() < 0.01,
                "{}",
                b.name
            );
            voices += b.voices.len();
        }
        assert_eq!(voices, BED_VOICES);
        const { assert!(BED_VOICES < SLOTS) };
    }

    /// AIR.md 9.3: six hours of the gust have a mean of nothing, a spread of 0.37 and lie
    /// beyond 0.8 either way for 1.5 % of the time; it moves smoothly, between -1 and 1, and
    /// is the composer's model's at its knots.
    #[test]
    fn the_gust_never_comes_round_and_is_the_model_s() {
        let n = 6 * 3600 * 4;
        let (mut sum, mut sq, mut beyond) = (0.0, 0.0, 0);
        let mut last = gust(0.0);
        for i in 0..n {
            let g = gust(f64::from(i) * 0.25);
            assert!((-1.0..=1.0).contains(&g));
            assert!((g - last).abs() < 0.3, "smooth at {i}");
            last = g;
            sum += g;
            sq += g * g;
            beyond += usize::from(g.abs() > 0.8);
        }
        let mean = sum / f64::from(n);
        let spread = (sq / f64::from(n) - mean * mean).sqrt();
        let share = beyond as f64 / f64::from(n);
        assert!(mean.abs() < 0.01, "mean {mean}");
        assert!((0.35..=0.39).contains(&spread), "spread {spread}");
        assert!((0.008..=0.025).contains(&share), "beyond 0.8: {share}");
        // At a knot of both waves (t = 0, and 91 s: 13 periods of 7 s, 35 of 2.6) the gust is
        // the waves' knots weighed, as the model reckons them.
        for (t, k) in [(0.0, [0, 0]), (91.0, [13, 35])] {
            let want = 0.65 * knot(k[0], 0) + 0.35 * knot(k[1], 1);
            assert!((gust(t) - want).abs() < 1e-9);
        }
        assert!(
            (knot(0, 0) - (0x1210_d00f_u32 as f64 / 4_294_967_295.0 * 2.0 - 1.0)).abs() < 1e-12
        );
    }

    #[test]
    fn a_thing_is_half_as_loud_at_its_reach_and_silent_at_eight_times_it() {
        assert_eq!(falloff(0.0, 10.0), 1.0);
        assert!((falloff(10.0, 10.0) - 0.5).abs() < 1e-6);
        assert!(
            (falloff(60.0, 10.0) - 10.0 / 70.0).abs() < 1e-6,
            "no fade before the last quarter"
        );
        assert!(falloff(70.0, 10.0) < 10.0 / 80.0 * 0.51);
        assert_eq!(falloff(80.0, 10.0), 0.0);
        assert_eq!(falloff(500.0, 3.0), 0.0);
    }

    /// AIR.md 6 and 10: the things a `gm_sound` names are the composer's rows, each named
    /// once; their loops are loop patches and their one-shots are not; running water is
    /// louder the faster it runs, within 0.4 and 1.
    #[test]
    fn the_things_a_place_names_are_the_composer_s() {
        for (i, t) in THINGS.iter().enumerate() {
            assert_eq!(
                THINGS.iter().position(|o| o.name == t.name),
                Some(i),
                "{} once",
                t.name
            );
            assert!(std::ptr::eq(thing_named(t.name).unwrap(), *t));
            assert!(t.reach_m > 0.0);
            assert!(!t.layers.is_empty() || t.shots.is_some(), "{}", t.name);
            for (patch, gain, pitch) in t.layers {
                assert!(patch.is_loop(), "{}", t.name);
                assert!((0.0..=1.0).contains(gain) && (0.25..=4.0).contains(pitch));
            }
            let one = match t.shots {
                None => vec![],
                Some(Shots::Pops { patch, .. } | Shots::Bouts { patch, .. }) => vec![patch],
                Some(Shots::Peal { patch, .. }) => vec![patch],
                Some(Shots::Turn {
                    patch, turn_patch, ..
                }) => vec![patch, turn_patch],
            };
            assert!(one.iter().all(|p| !p.is_loop()), "{}", t.name);
        }
        assert!(thing_named("great_bell").is_none() && thing_named("").is_none());
        assert_eq!(stream_gain(STREAM_FULL), 1.0);
        assert_eq!(stream_gain(9.0), 1.0);
        assert_eq!(stream_gain(0.0), STREAM_LEAST);
        let mill = 20.0 * stream_gain(0.8).log10();
        assert!((-4.1..=-3.9).contains(&mill), "{mill} dB");
    }
}
