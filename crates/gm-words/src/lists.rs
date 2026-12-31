//! The lint's lists as data (assets/words/lint.toml, docs/WORDS.md 6). Shared with the build
//! script, which bakes the shipped file in.

/// What a words table is held to.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Lists {
    /// Whole words no player reads, lower case.
    pub banned: Vec<String>,
    /// The shape rules that are on, by name.
    pub shapes: Vec<String>,
    /// Keys exempt from the banned terms.
    pub allow_terms: Vec<String>,
    /// Key patterns exempt from the lower-case start.
    pub allow_lower: Vec<String>,
    /// Key patterns that are formats: only characters and placeholders are checked.
    pub formats: Vec<String>,
    /// The characters allowed beside printable ASCII.
    pub also: String,
    /// The letters allowed beside those in every string but `display`'s (Gaj's ten).
    pub letters: String,
    /// Key patterns of the strings the display face draws, which has none of `letters`.
    pub display: Vec<String>,
    /// Key patterns of the strings another reader holds to printable ASCII, so none of
    /// `letters` either (a body's blurb: gm-content's `checked_blurb`).
    pub ascii: Vec<String>,
    /// Length limits by key pattern.
    pub limits: Vec<(String, usize)>,
    /// The placeholders a string may use (`k.*` is always allowed).
    pub placeholders: Vec<String>,
}

/// The sections whose second name is a content key, found by string at run time
/// (`find("ability", "fire_blow", "name")`).
pub const FAMILIES: &[&str] = &[
    "ability",
    "attribute",
    "body",
    "cell",
    "companion",
    "creature",
    "element",
    "fixture",
    "item",
    "layer",
    "material",
    "person",
    "place",
    "quest",
    "questsay",
    "stage",
    "stat",
    "status",
    "style",
    "trial",
];
