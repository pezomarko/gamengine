//! What the hub says to a player about the start phase (START.md 6): every sentence of
//! the journey's requests that reaches a screen, in one place, so that the words pass
//! and the lint of machine language have one file to read. The zone passes them to the
//! client as they are.

use gm_core::build::ContentPack;
use gm_hub_proto::names::{ACCOUNT_LEAST, AccountFault};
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

/// `SetBuild` for a character the rite has bound: `HubError::Bound`'s own words.
pub const BOUND: &str = "your build was bound at the rite and cannot change";
/// `SetBuild` that would change the body.
pub const BODY_FOR_KEEPS: &str = "a body is for keeps: only its points, elements and mode change";
/// `SetBuild` or a new character with abilities slotted by hand (MATRIX.md 20), or a
/// preset for an account that is no bot's.
pub const NOTHING_BOUGHT: &str =
    "nothing is bought: a build is its points, its elements and its mode";
/// `SetBuild` for a character made of a preset (a bot's): it has no body.
pub const NO_BODY: &str = "this character has no body of its own: its build is a preset's";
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
    /// The files the servers' sweep has been through say nothing of their own (WORDS.md
    /// 5.4): no string of three words is left in them but what the database is asked
    /// and what a log is told. A file joins the list when its sentences have moved to
    /// the table; the list only grows.
    #[test]
    fn the_swept_files_say_only_what_the_table_says() {
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let sql = ["select ", "insert ", "update ", "delete ", "with "];
        for file in ["party.rs", "rite.rs"] {
            let source = std::fs::read_to_string(src.join(file)).unwrap();
            let code: String = source
                .lines()
                .map(|line| line.split("//").next().unwrap_or(""))
                .filter(|line| {
                    let line = line.trim_start();
                    !["info!(", "warn!(", "debug!(", "error!("]
                        .iter()
                        .any(|log| line.starts_with(log))
                })
                .collect::<Vec<_>>()
                .join("\n");
            for quoted in code.split('"').skip(1).step_by(2) {
                let words = quoted.split_whitespace().filter(|w| w.len() > 1).count();
                let asked_of_the_database = sql.iter().any(|verb| quoted.starts_with(verb))
                    || quoted.contains("$1")
                    || quoted.contains(" = ");
                // (A log's line that carries an error: `"...: {e}"`, on a line of its own
                // under the macro's name.)
                let told_to_the_log = quoted.contains("{e}") || quoted.contains("{e:?}");
                assert!(
                    words < 3 || asked_of_the_database || told_to_the_log,
                    "{file} still says {quoted:?} itself"
                );
            }
        }
    }
}
