//! The palette as constants (LOOK.md 2.1): written by scripts/dev/skin-gen.py from
//! assets/content/ui/palette.toml, in linear light with straight alpha, as the HUD's
//! shader counts. Do not edit: change the table and run the script (a test in
//! `theme` holds this file to the table).
#![allow(dead_code)]

pub const OAK: [f32; 4] = [0.01764, 0.01033, 0.00700, 1.00000];
pub const OAK_DEEP: [f32; 4] = [0.00750, 0.00518, 0.00402, 1.00000];
pub const OAK_RISE: [f32; 4] = [0.03560, 0.02029, 0.01229, 1.00000];
pub const OAK_LINE: [f32; 4] = [0.07421, 0.04231, 0.02416, 1.00000];
pub const PIT: [f32; 4] = [0.00368, 0.00273, 0.00212, 1.00000];
pub const PLATE: [f32; 4] = [0.01096, 0.00700, 0.00518, 0.94118];
pub const TOOLTIP: [f32; 4] = [0.01096, 0.00700, 0.00518, 1.00000];
pub const RISE_TOP: [f32; 4] = [0.06125, 0.03560, 0.02315, 1.00000];
pub const HOT: [f32; 4] = [0.05951, 0.03434, 0.02315, 1.00000];
pub const HOT_TOP: [f32; 4] = [0.09531, 0.05448, 0.03689, 1.00000];
pub const OFF_FILL: [f32; 4] = [0.01444, 0.00913, 0.00605, 1.00000];
pub const OFF_LINE: [f32; 4] = [0.03955, 0.02416, 0.01444, 1.00000];
pub const ROW_ON: [f32; 4] = [0.04231, 0.02519, 0.01370, 1.00000];
pub const BRONZE: [f32; 4] = [0.39157, 0.23455, 0.04971, 1.00000];
pub const BRONZE_HI: [f32; 4] = [0.76815, 0.55834, 0.19462, 1.00000];
pub const BRONZE_LO: [f32; 4] = [0.11193, 0.05951, 0.01444, 1.00000];
pub const GOLD: [f32; 4] = [0.89627, 0.62396, 0.14413, 1.00000];
pub const GOLD_HOT: [f32; 4] = [0.93869, 0.71569, 0.25415, 1.00000];
pub const GOLD_FOOT: [f32; 4] = [0.58408, 0.35640, 0.04971, 1.00000];
pub const LEAD_OFF: [f32; 4] = [0.36625, 0.26636, 0.09759, 1.00000];
pub const LEAD_OFF_LINE: [f32; 4] = [0.45079, 0.33716, 0.13843, 1.00000];
pub const BONE: [f32; 4] = [0.90466, 0.83880, 0.70838, 1.00000];
pub const DIM: [f32; 4] = [0.53948, 0.45641, 0.33245, 1.00000];
pub const OFF: [f32; 4] = [0.36625, 0.29614, 0.21586, 1.00000];
pub const GOOD: [f32; 4] = [0.20156, 0.53948, 0.11193, 1.00000];
pub const BAD: [f32; 4] = [0.85499, 0.16203, 0.11697, 1.00000];
pub const PAPER: [f32; 4] = [0.82279, 0.73791, 0.55201, 1.00000];
pub const PAPER_SHADE: [f32; 4] = [0.71569, 0.62396, 0.42327, 1.00000];
pub const PAPER_EDGE: [f32; 4] = [0.48515, 0.37626, 0.20156, 1.00000];
pub const INK: [f32; 4] = [0.02315, 0.01444, 0.00913, 1.00000];
pub const INK_DIM: [f32; 4] = [0.10224, 0.07036, 0.04092, 1.00000];
pub const INK_OFF: [f32; 4] = [0.13287, 0.09531, 0.05613, 1.00000];
pub const INK_RED: [f32; 4] = [0.32314, 0.02315, 0.01370, 1.00000];
pub const INK_GREEN: [f32; 4] = [0.02217, 0.12744, 0.02029, 1.00000];
pub const BAR_PAPER: [f32; 4] = [0.48515, 0.40198, 0.24620, 1.00000];
pub const HP: [f32; 4] = [0.58408, 0.03820, 0.02519, 1.00000];
pub const ST: [f32; 4] = [0.74540, 0.47932, 0.04231, 1.00000];
pub const MP: [f32; 4] = [0.04971, 0.23840, 0.67244, 1.00000];
pub const FOE: [f32; 4] = [0.39157, 0.06663, 0.04971, 1.00000];
pub const FOE_LO: [f32; 4] = [0.11193, 0.01850, 0.01444, 1.00000];
pub const ALLY: [f32; 4] = [0.02624, 0.10946, 0.27468, 1.00000];
pub const GOOD_LO: [f32; 4] = [0.04667, 0.14413, 0.02956, 1.00000];
pub const SHINE: [f32; 4] = [1.00000, 1.00000, 1.00000, 0.21961];
pub const SHADE: [f32; 4] = [0.00368, 0.00243, 0.00182, 0.45098];
pub const SHADE_DEEP: [f32; 4] = [0.00368, 0.00243, 0.00182, 0.72157];
pub const GHOST: [f32; 4] = [0.04667, 0.02843, 0.01764, 1.00000];
pub const SILVER: [f32; 4] = [0.58408, 0.61050, 0.64448, 1.00000];
pub const SILVER_LO: [f32; 4] = [0.14996, 0.16203, 0.18782, 1.00000];
pub const FIRE: [f32; 4] = [0.78354, 0.12477, 0.02315, 1.00000];
pub const WATER: [f32; 4] = [0.04971, 0.27468, 0.67244, 1.00000];
pub const GRASS: [f32; 4] = [0.10946, 0.40198, 0.06125, 1.00000];
pub const ELECTRIC: [f32; 4] = [0.80695, 0.60383, 0.04231, 1.00000];
pub const GROUND: [f32; 4] = [0.39157, 0.22697, 0.07819, 1.00000];
pub const AIR: [f32; 4] = [0.27468, 0.62396, 0.57758, 1.00000];
