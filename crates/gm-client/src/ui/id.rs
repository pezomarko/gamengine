//! A widget's name (CLIENT.md 3): what the toolkit keeps its focus, its caret and its scroll
//! under, and what a UI script and a test address it by. It does not change when the words
//! on the widget do.

/// `<screen>.<part>[.<thing>]`: lower-case ASCII letters, digits and `_`, parts joined by
/// dots (`login.submit`, `create.body.elder`, `hud.cell.2`).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Id(String);

impl Id {
    /// An id written out in the code; `id!("menu.back")` is the short form.
    pub fn lit(text: &str) -> Id {
        debug_assert!(Id::well_formed(text), "not a widget id: {text:?}");
        Id(text.to_string())
    }

    /// An id under `self` for one of several things told apart by a key or a word: the
    /// part is lower-cased and whatever is not a letter or a digit becomes `_`
    /// (`id!("create.body").of("Elder")` is `create.body.elder`).
    pub fn of(&self, part: &str) -> Id {
        let mut out = format!("{}.", self.0);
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

    /// An id under `self` for the `n`th of several (`id!("hud.cell").n(2)` is `hud.cell.2`).
    pub fn n(&self, n: usize) -> Id {
        Id(format!("{}.{n}", self.0))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Whether `text` is shaped like an id: parts of `a-z`, `0-9` and `_`, joined by dots.
    pub fn well_formed(text: &str) -> bool {
        !text.is_empty()
            && text.split('.').all(|part| {
                !part.is_empty()
                    && part
                        .bytes()
                        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
            })
    }
}

impl std::fmt::Display for Id {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// A widget's id written out: `id!("login.submit")`.
#[macro_export]
macro_rules! id {
    ($text:literal) => {
        $crate::ui::Id::lit($text)
    };
}
