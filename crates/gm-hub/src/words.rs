//! What the hub says to a player about the start phase (START.md 6): every sentence of
//! the journey's requests that reaches a screen, in one place, so that the words pass
//! and the lint of machine language have one file to read. The zone passes them to the
//! client as they are.

use gm_core::build::{Build, BuildError, ContentPack};
use gm_hub_proto::names::{ACCOUNT_LEAST, AccountFault, NameFault};
use gm_hub_proto::protocol::HubError;
use gm_net::control::WARDEN;
use gm_words::{W, say, w};

use crate::rite::Refused;

/// What is wrong with a new account's name (HUB.md 4), in the words table's sentences.
pub fn account(fault: AccountFault) -> String {
    match fault {
        AccountFault::TooShort => say(W::SaidAccountShortText, &[("need", ACCOUNT_LEAST.into())]),
        AccountFault::TooLong(most) => say(W::SaidAccountLongText, &[("limit", most.into())]),
        AccountFault::Space => w(W::SaidAccountSpaceText).into(),
        AccountFault::Character(c) => {
            // (One that cannot be seen is shown as its code.)
            let which = if c.is_control() {
                c.escape_unicode().to_string()
            } else {
                c.to_string()
            };
            say(W::SaidAccountCharacterText, &[("text", (&which).into())])
        }
    }
}

/// What is wrong with a new character's name (HUB.md 4), as the screen that asked says it
/// while it is typed.
pub fn name(fault: NameFault) -> &'static str {
    w(match fault {
        NameFault::TooShort => W::UiNameErrorTooShort,
        NameFault::TooLong => W::UiNameErrorTooLong,
        NameFault::FirstLetter => W::UiNameErrorFirstLetter,
        NameFault::Characters | NameFault::DoubleJoiner | NameFault::EndsWithJoiner => {
            W::UiNameErrorLetters
        }
        NameFault::Reserved => W::UiNameErrorReserved,
    })
}

/// A request no screen of the game sends (a template nobody knows, a quantity of nothing).
/// Whoever sent it is told that it is not possible; what is wrong with it is the log's.
pub fn malformed(what: impl std::fmt::Display) -> HubError {
    tracing::debug!("a request that is none: {what}");
    HubError::Invalid(w(W::SaidNotPossibleText).into())
}

/// Why the rules refuse a build, in the player's words, and in the rules' own for the log.
pub fn build(pack: &ContentPack, build: &Build, why: &BuildError) -> HubError {
    tracing::debug!("a build refused: {why}");
    HubError::Invalid(gm_content::words::build_refused(pack, build, why))
}

/// `SetBuild` for a character the rite has bound: `HubError::Bound`'s own words.
pub const BOUND: &str = "your build was bound at the rite and cannot change";
/// A zone reporting the rite as a trial it judged.
pub const RITE_IS_AN_ACT: &str = "the rite is performed at an altar, not reported";

/// Why the rite was not performed (START.md 3.2), as the player reads it, from the
/// words table: `None` for what is no sentence of the rite's (the character plays
/// elsewhere by now; a fault of the hub's own). A stage is named as the pack names it.
pub fn rite(why: &Refused, pack: &ContentPack) -> Option<String> {
    Some(match why {
        Refused::Elsewhere | Refused::Other(_) => return None,
        // The commonest way to be early has its own sentence.
        Refused::Stage(trial) if trial == WARDEN => w(W::SaidRiteWardenStandsText).into(),
        Refused::Stage(trial) => {
            let stage = pack
                .stage_of(trial)
                .map_or(trial.as_str(), |(_, stage)| stage.name.as_str());
            say(W::SaidRiteNotReadyText, &[("stage", stage.into())])
        }
        Refused::BuildChanged => w(W::SaidRiteBuildChangedText).into(),
        Refused::Bought => w(W::SaidRiteBuildBoughtText).into(),
        Refused::Done => w(W::SaidRiteDoneText).into(),
        Refused::Awake => w(W::SaidRiteEssenceAwakeText).into(),
        Refused::NotCarried => w(W::SaidRiteWeaponGoneText).into(),
        Refused::Listed => w(W::SaidRiteForSaleText).into(),
        Refused::Offered => w(W::SaidRiteOfferedText).into(),
        Refused::NoForm => w(W::SaidRiteNoFormText).into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every fault of a name and of an account has its sentence, and none breaks the
    /// lint's lists.
    #[test]
    fn every_fault_is_a_sentence_of_the_table() {
        use gm_words::lint;
        let lists = lint::shipped();
        let mut said: Vec<String> = [
            NameFault::TooShort,
            NameFault::TooLong,
            NameFault::FirstLetter,
            NameFault::Characters,
            NameFault::DoubleJoiner,
            NameFault::EndsWithJoiner,
            NameFault::Reserved,
        ]
        .map(|fault| name(fault).to_string())
        .into();
        said.extend(
            [
                AccountFault::TooShort,
                AccountFault::TooLong(32),
                AccountFault::Space,
                AccountFault::Character('+'),
            ]
            .map(account),
        );
        for text in said {
            assert!(lint::drawn(&text, &lists).is_empty(), "{text:?}");
        }
    }

    /// The source without what a player never reads: comments, and what is inside a call
    /// that tells a log or the operator (`malformed`, `Malformed`: `said.not_possible` is
    /// what the asker hears).
    fn spoken(source: &str) -> String {
        let code: String = source
            .lines()
            .map(|line| line.split("//").next().unwrap_or(""))
            .collect::<Vec<_>>()
            .join("\n");
        let quiet = [
            "info!(",
            "warn!(",
            "debug!(",
            "error!(",
            ".expect(",
            "ensure!(",
            "anyhow!(",
            "#[error(",
            "malformed(",
            "Malformed(",
            ".log(",
        ];
        let mut out = String::new();
        let mut rest = code.as_str();
        while let Some((at, mark)) = quiet
            .iter()
            .filter_map(|m| rest.find(m).map(|at| (at, m)))
            .min()
        {
            out.push_str(&rest[..at]);
            let mut depth = 0;
            let mut end = rest.len();
            for (i, c) in rest[at + mark.len() - 1..].char_indices() {
                match c {
                    '(' => depth += 1,
                    ')' => depth -= 1,
                    _ => {}
                }
                if depth == 0 {
                    end = at + mark.len() + i;
                    break;
                }
            }
            rest = &rest[end..];
        }
        out + rest
    }

    /// The files the servers' sweep has been through say nothing of their own (WORDS.md
    /// 5.4): no string of three words is left in them but what the database is asked,
    /// what a log or the operator is told, and what a zone's own requests are refused
    /// with (`TO_A_ZONE`: read in the zone's log). A file joins the list when its
    /// sentences have moved to the table; the list only grows.
    #[test]
    fn the_swept_files_say_only_what_the_table_says() {
        const TO_A_ZONE: [&str; 11] = [
            "the replay was cut short",
            "the upload was cut short: {e}",
            "the upload took too long",
            "that is not a line",
            "too many grants",
            "coin drops are tiny",
            "a zone takes one client at least",
            "the zone requires an unknown trial",
            "{trial:?} is not a trial of the map {map:?}",
            "replaced by a new zone process",
            "trust tier {min_trust}",
        ];
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let sql = [
            "select ",
            "insert ",
            "update ",
            "delete ",
            "with ",
            "truncate ",
        ];
        let mut own = Vec::new();
        for file in [
            "party.rs",
            "economy.rs",
            "db.rs",
            "ladder.rs",
            "hands.rs",
            "rite.rs",
            "starter.rs",
            "hub/mod.rs",
            "hub/accounts.rs",
            "hub/build.rs",
            "hub/characters.rs",
            "hub/market.rs",
            "hub/moderation.rs",
            "hub/rite.rs",
            "hub/zones.rs",
        ] {
            let source = std::fs::read_to_string(src.join(file)).unwrap();
            // (A file's own tests say what they like.)
            let source = source.split("#[cfg(test)]").next().unwrap();
            for quoted in spoken(source).split('"').skip(1).step_by(2) {
                let quoted = quoted.trim();
                let words = quoted
                    .split_whitespace()
                    .filter(|w| w.len() > 1 && w.chars().any(char::is_alphabetic))
                    .count();
                let asked_of_the_database = sql.iter().any(|verb| quoted.starts_with(verb))
                    || quoted.contains("$1")
                    || quoted.contains(" = ");
                if words >= 3 && !asked_of_the_database && !TO_A_ZONE.contains(&quoted) {
                    own.push(format!("{file} still says {quoted:?} itself"));
                }
            }
        }
        assert!(own.is_empty(), "{own:#?}");
    }
}
