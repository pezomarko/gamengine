//! How a number is written for a player (docs/WORDS.md 3.5). Nothing else in the game formats
//! a number a player reads.

use crate::{Arg, P, W, count as counted, say, w};

/// A multiplier as a change against its baseline: 1.16 is `+16%`, 0.84 is `−16%`.
pub fn signed_pct(multiplier: f32) -> String {
    let change = ((multiplier - 1.0) * 100.0).round() as i32;
    if change < 0 {
        format!("\u{2212}{}%", -change)
    } else {
        format!("+{change}%")
    }
}

/// A share as a whole per cent: 0.13 is `13%`.
pub fn pct(share: f32) -> String {
    format!("{}%", (share * 100.0).round() as i32)
}

/// Milliseconds as a person says them: `0.6 s`, `6 s`, `35 s`, `1 min 30 s`, `2 min`,
/// `1 h 20 min`.
pub fn secs(ms: u32) -> String {
    let whole = (ms + 500) / 1000;
    // Tenths in whole numbers, a half rounding up: 450 ms is `0.5 s` as 453 ms is. (As a
    // float 0.45 is 0.44999999 and prints `0.4`: the character page said 0.4 s in the 20 Hz
    // town for the Fists the selector called 0.5 s at 64 Hz, 2026-12-23.)
    let tenths = (ms + 50) / 100;
    if ms < 9_950 && !tenths.is_multiple_of(10) {
        format!("{}.{} s", tenths / 10, tenths % 10)
    } else if whole < 60 {
        format!("{whole} s")
    } else if whole < 600 && !whole.is_multiple_of(60) {
        format!("{} min {} s", whole / 60, whole % 60)
    } else if whole < 3600 {
        format!("{} min", whole / 60)
    } else if (whole / 60).is_multiple_of(60) {
        format!("{} h", whole / 3600)
    } else {
        format!("{} h {} min", whole / 3600, (whole / 60) % 60)
    }
}

/// What is left on a clock: `2:41`. (The last second is a second, not nothing.)
pub fn clock(ms: u32) -> String {
    let secs = ms.div_ceil(1000);
    format!("{}:{:02}", secs / 60, secs % 60)
}

/// A rate a second: `+1.4/s`.
pub fn rate(per_second: f32) -> String {
    format!("+{per_second:.1}/s")
}

/// A length of the engine (32 units to the metre) in words where a word is true, else in
/// whole metres: `arm's length`, `a long reach`, `12 m`.
pub fn reach(units: f32) -> String {
    let metres = units / 32.0;
    if metres <= 2.0 {
        w(W::UnitArmsLength).to_string()
    } else if metres <= 3.0 {
        w(W::UnitLongReach).to_string()
    } else {
        say(W::UnitMetres, &[("n", Arg::Int(metres.round() as i64))])
    }
}

/// A length of the engine in whole metres, one at least: `5 m`. For a radius or a distance
/// travelled, where a word like "arm's length" would be no measure.
pub fn metres(units: f32) -> String {
    let n = (units / 32.0).round().max(1.0) as i64;
    say(W::UnitMetres, &[("n", Arg::Int(n))])
}

/// Coin, held in silver, a hundred to the gold: `3 gold 20 silver`, `20 silver`, `No coin`.
pub fn coin(silver: i64) -> String {
    let (gold, rest) = (silver / 100, silver % 100);
    let (gold_text, rest_text) = (grouped(gold), rest.to_string());
    match (gold, rest) {
        (0, 0) => w(W::CoinNone).to_string(),
        (0, _) => say(W::CoinSilver, &[("n", Arg::Text(&rest_text))]),
        (_, 0) => say(W::CoinGold, &[("n", Arg::Text(&gold_text))]),
        _ => say(
            W::CoinBoth,
            &[
                ("gold", Arg::Text(&gold_text)),
                ("silver", Arg::Text(&rest_text)),
            ],
        ),
    }
}

/// Coin inside a sentence, where there may be none: `You have 20 silver`, `You have no coin`.
pub fn coin_in(silver: i64) -> String {
    match silver {
        0 => w(W::CoinNoneIn).to_string(),
        n => coin(n),
    }
}

/// How many of a thing after its name: `×3`.
pub fn times(n: u32) -> String {
    say(W::UnitTimes, &[("n", Arg::Int(n as i64))])
}

/// Paces, counted: `1 pace`, `12 paces`.
pub fn paces(n: u32) -> String {
    counted(P::UnitPaces, n as i64, &[])
}

/// A whole number with its thousands apart: `100,000`.
fn grouped(n: i64) -> String {
    let digits = n.abs().to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    if n < 0 { format!("\u{2212}{out}") } else { out }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_multiplier_is_a_signed_percent_against_its_baseline() {
        assert_eq!(signed_pct(1.16), "+16%");
        assert_eq!(signed_pct(0.84), "\u{2212}16%");
        assert_eq!(signed_pct(0.88), "\u{2212}12%");
        assert_eq!(signed_pct(1.0), "+0%");
        assert_eq!(signed_pct(280.32 / 300.0), "\u{2212}7%");
        assert_eq!(pct(0.13), "13%");
        assert_eq!(pct(0.5), "50%");
    }

    #[test]
    fn time_is_said_in_seconds_minutes_and_hours() {
        assert_eq!(secs(600), "0.6 s");
        assert_eq!(secs(6000), "6 s");
        assert_eq!(secs(1500), "1.5 s");
        // A half rounds up, in whole numbers: a tick's rounding cannot turn 0.5 into 0.4.
        assert_eq!(secs(450), "0.5 s");
        assert_eq!(secs(453), "0.5 s");
        assert_eq!(secs(449), "0.4 s");
        assert_eq!(secs(1450), "1.5 s");
        assert_eq!(secs(950), "1 s");
        assert_eq!(secs(1040), "1 s");
        assert_eq!(secs(16), "0 s");
        assert_eq!(secs(9_960), "10 s");
        assert_eq!(secs(35_000), "35 s");
        assert_eq!(secs(90_000), "1 min 30 s");
        assert_eq!(secs(120_000), "2 min");
        assert_eq!(secs(4_800_000), "1 h 20 min");
        assert_eq!(secs(7_200_000), "2 h");
        assert_eq!(rate(1.4), "+1.4/s");
    }

    #[test]
    fn a_length_is_a_word_or_whole_metres_and_never_units() {
        assert_eq!(reach(48.0), "arm's length");
        assert_eq!(reach(84.0), "a long reach");
        assert_eq!(reach(384.0), "12 m");
        assert_eq!(reach(700.0), "22 m");
        assert_eq!(metres(160.0), "5 m");
        assert_eq!(metres(10.0), "1 m");
    }

    #[test]
    fn coin_is_gold_and_silver_in_words() {
        assert_eq!(coin(320), "3 gold 20 silver");
        assert_eq!(coin(20), "20 silver");
        assert_eq!(coin(100), "1 gold");
        assert_eq!(coin(0), "No coin");
        assert_eq!((coin_in(0), coin_in(20)), ("no coin".into(), coin(20)));
        assert_eq!(coin(10_000_005), "100,000 gold 5 silver");
        assert_eq!(times(3), "\u{d7}3");
        assert_eq!(paces(1), "1 pace");
        assert_eq!(paces(12), "12 paces");
    }
}
