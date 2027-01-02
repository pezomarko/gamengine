//! Who plays what: the `[[play]]` rows of `anims.toml` as the bench changes them. A player is
//! an ability or a hold's plain blow, cast or guard; its rows are the ones the game goes by
//! (`gm_model::anim::row_of`), and giving it a movement or other legs changes these rows and no
//! other. The text is written as the grips' is ([`super::write`]): a changed value over its own
//! place, a new row behind the others.

use gm_content::plays::{ANY, PlayRow};
use gm_core::sim::anim;

use super::toml::{self, Item, Section};
use super::write::{Edits, laid, whole};

/// What of a body's doings a player is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    Blow,
    Cast,
    Guard,
}

impl Kind {
    /// The states of the table's rows that are it.
    pub fn states(self) -> &'static [&'static str] {
        match self {
            Kind::Blow => &["blow"],
            Kind::Cast => &["cast"],
            Kind::Guard => &["guard", "parry"],
        }
    }

    /// The state it begins with.
    pub fn state(self) -> u8 {
        match self {
            Kind::Blow => anim::WINDUP,
            Kind::Cast => anim::CAST,
            Kind::Guard => anim::GUARD,
        }
    }

    pub fn words(self) -> &'static str {
        match self {
            Kind::Blow => "blow",
            Kind::Cast => "cast",
            Kind::Guard => "guard",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Who {
    /// An ability's own, whatever is held.
    Ability(String),
    /// Every blow, cast or guard of the hold that has no row of its own.
    Hold(String),
    /// A movement (its key) that nobody plays yet.
    Nobody(String),
}

/// Who plays, and what kind of thing it is.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Player {
    pub who: Who,
    pub kind: Kind,
}

/// The ability a movement that nobody plays is shown by: no table's (a key has no space).
pub fn nobody(path: &str) -> String {
    format!("- {path}")
}

impl Player {
    pub fn ability(&self) -> Option<&str> {
        match &self.who {
            Who::Ability(key) => Some(key),
            _ => None,
        }
    }

    /// Whether a row is this player's own.
    pub fn owns(&self, row: &PlayRow) -> bool {
        let own = match &self.who {
            Who::Ability(key) => row.ability.as_ref() == Some(key),
            Who::Hold(hold) => row.ability.is_none() && row.hold == *hold,
            Who::Nobody(_) => false,
        };
        own && row.model.is_none() && self.kind.states().contains(&row.state.as_str())
    }

    pub fn rows(&self, all: &[PlayRow]) -> Vec<PlayRow> {
        all.iter().filter(|r| self.owns(r)).cloned().collect()
    }

    /// These rows in the place of the player's own.
    pub fn put(&self, all: &mut Vec<PlayRow>, rows: Vec<PlayRow>) {
        all.retain(|r| !self.owns(r));
        all.extend(rows);
        in_order(all);
    }

    /// A row of the player's own that plays what another one does.
    pub fn row_like(&self, state: &str, other: &PlayRow) -> PlayRow {
        PlayRow {
            state: state.to_string(),
            hold: match &self.who {
                Who::Hold(hold) => hold.clone(),
                _ => ANY.to_string(),
            },
            ability: self.ability().map(str::to_string),
            model: None,
            ..other.clone()
        }
    }

    /// Its name in the list of what is changed.
    pub fn key(row: &PlayRow) -> String {
        let of = match (&row.ability, &row.model) {
            (Some(ability), _) => ability.clone(),
            (None, Some(model)) => format!("look {model}"),
            (None, None) => format!("{} {}", row.hold, row.state),
        };
        format!("who plays: {of}")
    }
}

/// The rows as the bench keeps them: those of one player together (their order among
/// themselves is the table's and says something; the players' does not).
pub fn in_order(rows: &mut [PlayRow]) {
    let key = |r: &PlayRow| {
        (
            r.state.clone(),
            r.hold.clone(),
            r.ability.clone(),
            r.model.clone(),
        )
    };
    rows.sort_by_cached_key(key);
}

fn row(s: &Section) -> Result<PlayRow, String> {
    let word = |key: &str| s.get(key).and_then(Item::text).map(str::to_string);
    let yes = |key: &str| s.get(key).is_some_and(Item::yes);
    Ok(PlayRow {
        state: word("state").ok_or("a [[play]] row without `state`")?,
        hold: word("hold").unwrap_or(ANY.to_string()),
        clip: word("clip").ok_or("a [[play]] row without `clip`")?,
        speed: s.get("speed").and_then(Item::num).unwrap_or(0.0) as u16,
        legs: word("legs"),
        ability: word("ability"),
        model: word("model"),
        over: yes("over"),
        carry: yes("carry"),
        two: word("two"),
        path: word("path"),
        spin: yes("spin"),
    })
}

fn is_play(s: &Section) -> bool {
    s.path == ["play"]
}

/// The rows of a table's text, in the bench's order.
pub fn rows(sections: &[Section]) -> Result<Vec<PlayRow>, String> {
    let all = sections.iter().filter(|s| is_play(s)).map(row);
    let mut all = all.collect::<Result<Vec<_>, _>>()?;
    in_order(&mut all);
    Ok(all)
}

/// Everything of a table's text but its rows, as it is written.
pub fn others<'a>(text: &'a str, sections: &[Section]) -> Vec<&'a str> {
    let others = sections.iter().filter(|s| !is_play(s));
    others.map(|s| &text[s.head..s.end(text)]).collect()
}

fn row_text(r: &PlayRow) -> String {
    let mut out = format!("\n[[play]]\nstate = \"{}\"\n", r.state);
    let words = [
        ("hold", Some(&r.hold).filter(|h| *h != ANY)),
        ("ability", r.ability.as_ref()),
        ("model", r.model.as_ref()),
        ("clip", Some(&r.clip)),
        ("legs", r.legs.as_ref()),
        ("two", r.two.as_ref()),
        ("path", r.path.as_ref()),
    ];
    for (key, word) in words {
        if let Some(word) = word {
            out += &format!("{key} = \"{word}\"\n");
        }
    }
    if r.speed != 0 {
        out += &format!("speed = {}\n", r.speed);
    }
    for (key, _) in [("over", r.over), ("carry", r.carry), ("spin", r.spin)]
        .iter()
        .filter(|f| f.1)
    {
        out += &format!("{key} = true\n");
    }
    out
}

/// Which row now stands where a section's was: the one that is wholly the same, else the one
/// that differs in its legs and its movement, else one of the same player.
fn paired(was: &[PlayRow], now: &[PlayRow]) -> Vec<Option<usize>> {
    // (What of a row is looked at: all of it, all but what the bench sets, and less yet.)
    let but = |r: &PlayRow, step: u8| {
        let mut r = r.clone();
        if step > 0 {
            (r.legs, r.path) = (None, None);
        }
        if step > 1 {
            r.clip.clear();
        }
        r
    };
    let mut out: Vec<Option<usize>> = vec![None; was.len()];
    for step in 0..3 {
        for (i, row) in was.iter().enumerate() {
            if out[i].is_none() {
                let row = but(row, step);
                let free = |j: &usize| !out.contains(&Some(*j));
                out[i] = (0..now.len())
                    .filter(free)
                    .find(|j| row == but(&now[*j], step));
            }
        }
    }
    out
}

/// The text with the rows `now` in the place of its own.
pub fn written(text: &str, now: &[PlayRow]) -> Result<String, String> {
    let sections = toml::read(text)?;
    let sections: Vec<&Section> = sections.iter().filter(|s| is_play(s)).collect();
    let was = sections.iter().map(|s| row(s));
    let was = was.collect::<Result<Vec<_>, _>>()?;
    let pairs = paired(&was, now);
    let mut edits = Edits::new();
    for ((s, was), to) in sections.iter().zip(&was).zip(&pairs) {
        let end = s.end(text);
        let Some(to) = to.map(|j| &now[j]) else {
            edits.push((whole(text, s), String::new()));
            continue;
        };
        for (key, a, b) in [
            ("clip", Some(&was.clip), Some(&to.clip)),
            ("legs", was.legs.as_ref(), to.legs.as_ref()),
            ("path", was.path.as_ref(), to.path.as_ref()),
        ] {
            match (s.get(key), b) {
                _ if a == b => {}
                (Some(item), Some(b)) => edits.push((item.span.clone(), format!("\"{b}\""))),
                (None, Some(b)) => {
                    let line = if text[..end].ends_with('\n') {
                        ""
                    } else {
                        "\n"
                    };
                    edits.push((end..end, format!("{line}{key} = \"{b}\"\n")));
                }
                (Some(item), None) => {
                    let line = text[..item.span.start].rfind('\n').map_or(0, |n| n + 1);
                    let after = text[item.span.end..].find('\n');
                    let to = after.map_or(text.len(), |n| item.span.end + n + 1);
                    edits.push((line..to, String::new()));
                }
                (None, None) => {}
            }
        }
    }
    let at = sections.last().map_or(text.len(), |s| s.end(text));
    let new = (0..now.len()).filter(|j| !pairs.contains(&Some(*j)));
    let mut new = new.map(|j| row_text(&now[j])).peekable();
    let ends = text[..at].ends_with('\n') || edits.iter().any(|(r, _)| r.start == at);
    if new.peek().is_some() && !ends {
        edits.push((at..at, "\n".into()));
    }
    edits.extend(new.map(|text| (at..at, text)));
    Ok(laid(text, edits))
}
