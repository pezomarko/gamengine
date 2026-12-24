//! Determinism by construction (docs/WORLD.md 4, point 6): the collider's code does its sums
//! with f32 `+ - * /` and `sqrt`, which round alike on every machine and in WebAssembly, and
//! with nothing else that computes (comparisons, `abs`, `min`, `max`, `floor`, `ceil` and
//! conversions are exact); and no hashed container, whose order could reach an answer.

/// Names whose use would round differently from one machine to another, or iterate a hash.
const FORBIDDEN: [&str; 32] = [
    "sin",
    "cos",
    "tan",
    "asin",
    "acos",
    "atan",
    "atan2",
    "sin_cos",
    "sinh",
    "cosh",
    "tanh",
    "exp",
    "exp2",
    "exp_m1",
    "ln",
    "log",
    "log2",
    "log10",
    "ln_1p",
    "powf",
    "powi",
    "cbrt",
    "hypot",
    "mul_add",
    "recip",
    "to_radians",
    "to_degrees",
    "f64",
    "HashMap",
    "HashSet",
    "normalize",
    "length",
];

/// The identifiers of a file's code outside comments and its tests.
fn identifiers(source: &str) -> Vec<String> {
    let code = source.split("#[cfg(test)]").next().unwrap_or(source);
    let mut out = Vec::new();
    for line in code.lines() {
        let line = line.split("//").next().unwrap_or("");
        let mut word = String::new();
        for ch in line.chars().chain(std::iter::once(' ')) {
            if ch.is_alphanumeric() || ch == '_' {
                word.push(ch);
            } else if !word.is_empty() {
                out.push(std::mem::take(&mut word));
            }
        }
    }
    out
}

#[test]
fn the_collider_computes_only_with_arithmetic_that_rounds_alike_everywhere() {
    for (name, source) in [
        ("trace.rs", include_str!("../src/trace.rs")),
        ("ground.rs", include_str!("../src/ground.rs")),
        ("tile.rs", include_str!("../src/tile.rs")),
        ("solid.rs", include_str!("../src/solid.rs")),
        ("world.rs", include_str!("../src/world.rs")),
        ("piece.rs", include_str!("../src/piece.rs")),
    ] {
        let words = identifiers(source);
        assert!(words.len() > 300, "{name}: {} identifiers", words.len());
        for bad in FORBIDDEN {
            assert!(!words.iter().any(|w| w == bad), "{name} uses {bad}");
        }
    }
    // The scan itself sees what it is meant to see.
    let probe = "let a = x.sin(); // cos\nlet m: HashMap<u8, u8>;";
    assert_eq!(
        identifiers(probe),
        ["let", "a", "x", "sin", "let", "m", "HashMap", "u8", "u8"]
    );
}
