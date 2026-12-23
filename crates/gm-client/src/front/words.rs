use gm_hub_proto::names::{ACCOUNT_LEAST, AccountFault};
use gm_words::{W, say, w};

use super::*;

/// A ban's end as a day (UTC), or "for good" when it is further off than anybody plans.
pub fn day(unix: u64) -> String {
    const FOR_GOOD: u64 = 50 * 365 * 86_400;
    let now = web_time::SystemTime::now()
        .duration_since(web_time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    if unix > now + FOR_GOOD {
        return "for good".into();
    }
    // Days since 1970-01-01 to a civil date (Howard Hinnant's algorithm).
    let z = (unix / 86_400) as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("until {y:04}-{m:02}-{d:02}")
}

/// `ui.login_error.wrong` and `.taken` of the words table, held to it by a test: the page's
/// notice says them too, and a browser build has no table yet (WORDS.md 5.3).
pub(super) const WRONG: &str = "Wrong account name or password.";
pub(super) const TAKEN: &str = "That account name is taken. Log in instead, or choose another.";

/// What is wrong with a new account's name: the sentences the hub answers with
/// (`gm-hub/src/words.rs`).
pub(super) fn account_fault(fault: AccountFault) -> String {
    match fault {
        AccountFault::TooShort => say(W::SaidAccountShortText, &[("least", ACCOUNT_LEAST.into())]),
        AccountFault::TooLong(most) => say(W::SaidAccountLongText, &[("most", most.into())]),
        AccountFault::Space => w(W::SaidAccountSpaceText).into(),
        AccountFault::Character(c) => say(
            W::SaidAccountCharacterText,
            &[("which", (&c.to_string()).into())],
        ),
    }
}

/// A refusal in words a person can act on.
pub(super) fn words(step: Step, e: &RpcError) -> String {
    let RpcError::Refused(e) = e else {
        return e.to_string();
    };
    match (step, e) {
        (_, HubError::Credentials) => WRONG.into(),
        (Step::Register, HubError::Taken) => TAKEN.into(),
        (Step::Create, HubError::Taken) => "that name is taken".into(),
        (Step::Register | Step::Login, HubError::Busy) => "too many attempts; wait a minute".into(),
        (_, HubError::Banned { until, reason }) => {
            format!("this account is banned {}: {reason}", day(*until))
        }
        (Step::Enter, HubError::NotFound) => "no zone is up to enter".into(),
        (Step::Enter, HubError::Busy) => {
            "the character is still in a zone; try again in a moment".into()
        }
        (Step::Enter, HubError::Full) => "that zone is full".into(),
        (Step::Create, HubError::Full) => "an account has room for ten characters".into(),
        (Step::Enter, HubError::Locked(what)) => format!("that zone asks for {what}"),
        (_, HubError::Unauthorized) => "the session ended; log in again".into(),
        (_, HubError::Internal) => "the hub had a problem; try again".into(),
        (_, HubError::Invalid(what)) => what.clone(),
        (_, other) => other.to_string(),
    }
}

pub fn frame_name(frame: ArchetypeFrame) -> &'static str {
    match frame {
        ArchetypeFrame::Colossus => "colossus",
        ArchetypeFrame::Striker => "striker",
        ArchetypeFrame::Caster => "caster",
        ArchetypeFrame::Infiltrator => "infiltrator",
    }
}

/// Which of the characters and the archetypes a step of the arrows lands on: round
/// the ends.
pub(super) fn stepped(at: usize, step: i32, count: usize) -> usize {
    if count == 0 {
        return 0;
    }
    (at as i64 + step as i64).rem_euclid(count as i64) as usize
}

pub(super) fn played(seconds: u32) -> String {
    match seconds {
        0 => "new".into(),
        s if s < 3600 => format!("{} min", (s / 60).max(1)),
        s if s < 360_000 => format!("{} h {} m", s / 3600, s % 3600 / 60),
        s => format!("{} h", s / 3600),
    }
}
