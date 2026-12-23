//! What a character may be called (CLIENT.md 7). A name is read by other people, in the
//! chat and over a body, so it is made of what every client can draw, and no two names may
//! be told apart only by a second look: the hub keeps names unique by their *skeleton*.

/// The letters ASCII lacks that the client's font has (Gaj's alphabet).
const MARKED: &str = "čćđšžČĆĐŠŽ";

/// Words that are the game's own voice, as skeletons: no name is one of them, has one of
/// them as a word of its own, or is one with a number behind it.
const RESERVED: &[&str] = &[
    "zone",
    "system",
    "server",
    "admln",
    "admlns",
    "admlnlstrator",
    "moderator",
    "moderators",
    "mod",
    "mods",
    "gm",
    "gms",
    "gamemaster",
    "staff",
    "support",
    "offlclal",
    "hub",
    "gamenglne",
    "nobody",
];

/// What is wrong with a name (`check_name`): a fact a screen words, and `words` for the
/// places that still say a sentence.
#[derive(Clone, Copy, Debug, PartialEq, Eq, bitcode::Encode, bitcode::Decode)]
pub enum NameFault {
    /// Fewer than two characters.
    TooShort,
    /// More than 24 bytes (a marked letter counts for two).
    TooLong,
    /// It does not begin with a letter.
    FirstLetter,
    /// A character that is no letter, digit, space, hyphen or apostrophe.
    Characters,
    /// Two spaces, hyphens or apostrophes in a row.
    DoubleJoiner,
    /// It ends with a space, a hyphen or an apostrophe.
    EndsWithJoiner,
    /// One of the game's own words.
    Reserved,
}

impl NameFault {
    /// What is wrong, for the screen that asked.
    pub const fn words(self) -> &'static str {
        match self {
            NameFault::TooShort => "a name is two letters or more",
            NameFault::TooLong => "a name is 24 letters at most (a marked letter counts for two)",
            NameFault::FirstLetter => "a name begins with a letter",
            NameFault::Characters => {
                "a name is made of letters, digits, spaces, hyphens and apostrophes"
            }
            NameFault::DoubleJoiner => "a name has no two spaces or hyphens in a row",
            NameFault::EndsWithJoiner => "a name ends with a letter or a digit",
            NameFault::Reserved => "that name is the game's own",
        }
    }
}

/// A character's name as the hub takes it: trimmed, two characters or more and 24 bytes
/// at most, beginning with a letter, made of letters, digits and single spaces, hyphens
/// and apostrophes between them. The error says what is wrong, for the screen that asked.
pub fn character_name(name: &str) -> Result<String, &'static str> {
    check_name(name).map_err(NameFault::words)
}

/// `character_name`, with what is wrong as a fact.
pub fn check_name(name: &str) -> Result<String, NameFault> {
    // (The bytes first: what a client sends may be as long as a frame, and this is asked
    // on a zone's tick thread.)
    if name.len() > 24 + 64 {
        return Err(NameFault::TooLong);
    }
    let name = name.trim();
    if name.chars().count() < 2 {
        return Err(NameFault::TooShort);
    }
    if name.len() > 24 {
        return Err(NameFault::TooLong);
    }
    let letter = |c: char| c.is_ascii_alphabetic() || MARKED.contains(c);
    if !name.chars().next().is_some_and(letter) {
        return Err(NameFault::FirstLetter);
    }
    let mut joiner = false;
    for c in name.chars() {
        let joins = matches!(c, ' ' | '-' | '\'');
        if !(letter(c) || c.is_ascii_digit() || joins) {
            return Err(NameFault::Characters);
        }
        if joins && joiner {
            return Err(NameFault::DoubleJoiner);
        }
        joiner = joins;
    }
    if joiner {
        return Err(NameFault::EndsWithJoiner);
    }
    // The whole name, and each word of it, without the number it may end in: `Zone`,
    // `Z0ne`, `Zone 2`, `GM Bob`, `Moderator7`.
    let own = |word: &str| {
        let word = skeleton(word.trim_end_matches(|c: char| c.is_ascii_digit()));
        RESERVED.contains(&word.as_str())
    };
    if own(name) || name.split([' ', '-', '\'']).any(own) {
        return Err(NameFault::Reserved);
    }
    Ok(name.to_string())
}

/// What a name looks like at a glance: small letters without their marks, the digit 1 and
/// the letter i as an l (a capital I is a small l to the eye, and capitals do not tell
/// names apart), the digit 0 as an o, and nothing between the letters. Two names with one
/// skeleton are one name to the eye.
pub fn skeleton(name: &str) -> String {
    name.chars()
        .filter_map(|c| {
            Some(match c {
                'i' | 'I' | '1' | 'l' | 'L' => 'l',
                '0' | 'O' | 'o' => 'o',
                'č' | 'ć' | 'Č' | 'Ć' => 'c',
                'š' | 'Š' => 's',
                'ž' | 'Ž' => 'z',
                'đ' | 'Đ' => 'd',
                ' ' | '-' | '\'' => return None,
                c => c.to_ascii_lowercase(),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_what_everybody_can_read() {
        for good in [
            "Aldric",
            "Željko",
            "Ana-Marija",
            "O'Neil",
            "Red 5",
            "Xy",
            "ć1",
            "šđ",
            "Modesty",
            "Zoner",
            "Gmitar",
        ] {
            assert_eq!(character_name(good).as_deref(), Ok(good), "{good}");
        }
        assert_eq!(character_name("  Aldric  ").as_deref(), Ok("Aldric"));
        for bad in [
            "",
            "A",
            "5ive",
            " ",
            "-Aldric",
            "Aldric-",
            "Al  dric",
            "Al- dric",
            "Aldric!",
            "Zo\u{eb}",
            "Aldric\nZone: you win",
            "An exceedingly long name!",
            "ŽŽŽŽŽŽŽŽŽŽŽŽŽ",
            // One letter, however many bytes it is written in.
            "č",
            "Đ",
        ] {
            assert!(character_name(bad).is_err(), "{bad:?} was taken for a name");
        }
    }

    #[test]
    fn names_alike_at_a_glance_have_one_skeleton() {
        // A capital I for a small l, a zero for an o, a mark more or less, a space.
        for (a, b) in [
            ("Aldric", "AIdric"),
            ("Aldric", "A1dric"),
            ("Bob", "B0b"),
            ("Čedo", "Cedo"),
            ("Ćiro", "Čiro"),
            ("De Vil", "Devil"),
            ("ALDRIC", "aldric"),
        ] {
            assert_eq!(skeleton(a), skeleton(b), "{a} and {b}");
        }
        // The price: an i and an l are one letter here, capital or small.
        assert_eq!(skeleton("Mila"), skeleton("Mlla"));
        assert_ne!(skeleton("Mila"), skeleton("Mira"));
        // The game's own voice cannot be put on.
        for staff in [
            "Zone",
            "ZONE",
            "Z0ne",
            "Admin",
            "AdmIn",
            "System",
            "Moderator",
            "G-M",
            "Gamengine",
            // As a word of its own, and with a number behind it.
            "Zone 2",
            "Zone2",
            "Z0ne 7",
            "GM Bob",
            "Bob GM",
            "Moderator7",
            "Staff",
            "Official-Zone",
        ] {
            assert_eq!(
                character_name(staff),
                Err("that name is the game's own"),
                "{staff}"
            );
        }
        // Every reserved word is stored as its own skeleton.
        for word in RESERVED {
            assert_eq!(&skeleton(word), word);
        }
    }
}
