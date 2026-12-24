//! A widget's name (CLIENT.md 3): what the toolkit keeps its focus, its caret and its scroll
//! under, and what a UI script and a test address it by. It does not change when the words
//! on the widget do.

/// `<screen>.<part>[.<thing>]`: lower-case ASCII letters, digits and `_`, parts joined by
/// dots (`login.submit`, `create.body.elder`, `hud.cell.2`).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Id(String);

impl Id {
    /// An id written out in the code. `id!("menu.back")` is the way to write one: there
    /// the shape is checked when the client is built.
    pub fn lit(text: &str) -> Id {
        debug_assert!(Id::well_formed(text), "not a widget id: {text:?}");
        Id(text.to_string())
    }

    /// The id of one of several things told apart by a key or a word, under `base`:
    /// `Id::of("create.body", "elder")` is `create.body.elder`. The part is lower-cased,
    /// and whatever is not a letter or a digit becomes `_`.
    pub fn of(base: impl AsRef<str>, part: &str) -> Id {
        let mut out = Id::lit(base.as_ref()).0;
        out.push('.');
        for c in part.chars() {
            match c {
                'a'..='z' | '0'..='9' | '_' => out.push(c),
                'A'..='Z' => out.push(c.to_ascii_lowercase()),
                _ => out.push('_'),
            }
        }
        if part.is_empty() {
            out.push('_');
        }
        Id(out)
    }

    /// The id of the `n`th of several under `base` (`Id::n("hud.cell", 2)` is `hud.cell.2`).
    pub fn n(base: impl AsRef<str>, n: usize) -> Id {
        Id(format!("{}.{n}", base.as_ref()))
    }

    /// The `n`th under this id (`Id::of(base, "cell").n_of(2)`).
    pub fn n_of(&self, n: usize) -> Id {
        Id::n(self, n)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Whether `text` is shaped like an id: parts of `a-z`, `0-9` and `_`, joined by dots.
    pub const fn well_formed(text: &str) -> bool {
        let bytes = text.as_bytes();
        let mut part = 0;
        let mut i = 0;
        while i < bytes.len() {
            match bytes[i] {
                b'a'..=b'z' | b'0'..=b'9' | b'_' => part += 1,
                b'.' if part > 0 => part = 0,
                _ => return false,
            }
            i += 1;
        }
        part > 0
    }
}

impl AsRef<str> for Id {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for Id {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// A widget's id written out: `id!("login.submit")`. One that is not shaped like an id does
/// not build.
#[macro_export]
macro_rules! id {
    ($text:literal) => {{
        const { assert!($crate::ui::Id::well_formed($text), "not a widget id") };
        $crate::ui::Id::lit($text)
    }};
}
