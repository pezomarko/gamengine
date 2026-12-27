//! What the screens before the game say that is not a fixed line: a refusal as a sentence
//! a person can act on, a name's fault, how long a character was played, what a build is
//! called. Every sentence is the words table's (WORDS.md 5).

use gm_core::build::{Build, ContentPack};
use gm_hub_proto::names::{ACCOUNT_LEAST, AccountFault, NameFault};
use gm_hub_proto::player::PLAYER_VERSION;
use gm_words::{W, say, w};

use super::*;

/// A ban's end: the day (UTC), or `None` when it is further off than anybody plans.
pub fn day(unix: u64) -> Option<String> {
    const FOR_GOOD: u64 = 50 * 365 * 86_400;
    let now = web_time::SystemTime::now()
        .duration_since(web_time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    if unix > now + FOR_GOOD {
        return None;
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
    Some(format!("{y:04}-{m:02}-{d:02}"))
}

/// What is wrong with a new account's name: the sentences the hub answers with
/// (`gm-hub/src/words.rs`).
pub(super) fn account_fault(fault: AccountFault) -> String {
    match fault {
        AccountFault::TooShort => say(W::SaidAccountShortText, &[("need", ACCOUNT_LEAST.into())]),
        AccountFault::TooLong(most) => say(W::SaidAccountLongText, &[("limit", most.into())]),
        AccountFault::Space => w(W::SaidAccountSpaceText).into(),
        AccountFault::Character(c) => say(
            W::SaidAccountCharacterText,
            &[("text", (&c.to_string()).into())],
        ),
    }
}

/// What is wrong with a character's name (`gm_hub_proto::names`).
pub(super) fn name_fault(fault: NameFault) -> &'static str {
    match fault {
        NameFault::TooShort => w(W::UiNameErrorTooShort),
        NameFault::TooLong => w(W::UiNameErrorTooLong),
        NameFault::FirstLetter => w(W::UiNameErrorFirstLetter),
        NameFault::Characters | NameFault::DoubleJoiner | NameFault::EndsWithJoiner => {
            w(W::UiNameErrorLetters)
        }
        NameFault::Reserved => w(W::UiNameErrorReserved),
    }
}

/// A refusal in words a person can act on.
pub(super) fn words(step: Step, e: &RpcError) -> String {
    let e = match e {
        RpcError::Refused(e) => e,
        RpcError::Version(hub) => return w(another_build(*hub)).into(),
        RpcError::Other(_) => return w(W::UiLoginErrorNoServer).into(),
    };
    match (step, e) {
        (_, HubError::Credentials) => w(W::UiLoginErrorWrong).into(),
        (Step::Register, HubError::Taken) => w(W::UiLoginErrorTaken).into(),
        (Step::Create, HubError::Taken) => w(W::UiNameErrorTaken).into(),
        (Step::Register | Step::Login, HubError::Busy) => w(W::UiLoginErrorTooMany).into(),
        (_, HubError::Banned { until, reason }) => match day(*until) {
            Some(date) => say(
                W::UiLoginErrorBannedUntil,
                &[("date", date.as_str().into()), ("reason", reason.into())],
            ),
            None => say(W::UiLoginErrorBannedForGood, &[("reason", reason.into())]),
        },
        (Step::Enter, HubError::NotFound) => w(W::UiLoginErrorNoPlaceOpen).into(),
        (Step::Enter, HubError::Busy) => w(W::UiLoginErrorStillLeaving).into(),
        (Step::Enter, HubError::Full) => w(W::UiLoginErrorNoPlaceOpen).into(),
        (Step::Create, HubError::Full) => w(W::UiCharactersRoom).into(),
        (Step::Enter, HubError::Locked(trials)) => locked(trials),
        // (A dungeon asked for by name: who was in its raid is let in.)
        (Step::Enter, HubError::Closing { .. }) => w(W::UiLoginErrorNoPlaceOpen).into(),
        (_, HubError::Unauthorized) => w(W::UiLoginErrorSessionOver).into(),
        (_, HubError::Invalid(what)) => what.clone(),
        _ => w(W::UiLoginErrorServerTrouble).into(),
    }
}

/// What a player of an old copy reads: how to get the new one.
pub const OLD_COPY: W = if cfg!(target_arch = "wasm32") {
    W::UiLoginErrorOldPage
} else {
    W::UiLoginErrorOldClient
};

/// A hub of another build than this program: an old copy of the game is the player's to
/// change, a game server that is not up to date yet is not.
pub fn another_build(hub: u8) -> W {
    if hub > PLAYER_VERSION {
        OLD_COPY
    } else {
        W::UiLoginErrorServerTrouble
    }
}

/// A place that asks for a trial (the hub names its keys, `warden or rite`): the stages
/// by their names, where the table knows them.
fn locked(trials: &str) -> String {
    let stages: Vec<String> = trials
        .split(" or ")
        .filter_map(|key| gm_words::find("stage", key.trim(), "name"))
        .map(gm_words::in_sentence)
        .collect();
    if stages.is_empty() {
        return w(W::UiLoginErrorLocked).into();
    }
    let stage = gm_words::joined(&stages, W::ListOr);
    say(
        W::UiLoginErrorLockedUntil,
        &[("stage", stage.as_str().into())],
    )
}

pub fn frame_name(frame: ArchetypeFrame) -> &'static str {
    match frame {
        ArchetypeFrame::Colossus => w(W::UiGmSizeHuge),
        ArchetypeFrame::Striker => w(W::UiGmSizeMiddling),
        ArchetypeFrame::Caster => w(W::UiGmSizeSlight),
        ArchetypeFrame::Infiltrator => w(W::UiGmSizeSmall),
    }
}

/// Which of the characters and the bodies a step of the arrows lands on: round the ends.
pub(super) fn stepped(at: usize, step: i32, count: usize) -> usize {
    if count == 0 {
        return 0;
    }
    (at as i64 + step as i64).rem_euclid(count as i64) as usize
}

/// How long a character was played, as the list says it.
pub(super) fn played(seconds: u32) -> String {
    let time = match seconds {
        0 => return w(W::UiCharactersPlayedNew).into(),
        s if s < 3600 => format!("{} min", (s / 60).max(1)),
        s if s < 360_000 => format!("{} h {} min", s / 3600, s % 3600 / 60),
        s => format!("{} h", s / 3600),
    };
    say(W::UiCharactersPlayed, &[("time", time.as_str().into())])
}

/// A preset's name as a class is called (EQUIPMENT.md 2): its first letter up.
pub fn capitalised(name: &str) -> String {
    let mut chars = name.chars();
    match chars.next() {
        Some(c) => c.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// What a build is called (EQUIPMENT.md 2, BODIES.md 3.3): its body's name when it has a
/// body (`Brute`); else the preset it is, by its class name; `Custom` otherwise, and
/// `Custom (a Blade)` when every ability of a preset's kit is in it. The content names
/// the bodies and the presets; without it nothing is said.
pub fn class_name(pack: Option<&ContentPack>, b: &Build) -> String {
    let Some(pack) = pack else {
        return String::new();
    };
    // A preset by its name first (the arena's bots are presets with bodies, BODIES.md
    // 7.5: an Ironclad, not a Brute); a player's build by its body.
    if let Some(p) = pack.builds.iter().find(|p| &p.build == b) {
        return capitalised(&p.name);
    }
    if let Some(body) = b.body_def(pack) {
        return body.name.clone();
    }
    let kit: Vec<u16> = b.slots().into_iter().map(|(i, _)| i).collect();
    let near = pack.builds.iter().find(|p| {
        p.build.frame == b.frame && p.build.slots().into_iter().all(|(i, _)| kit.contains(&i))
    });
    match near {
        Some(p) => {
            let name = capitalised(&p.name);
            let article = match name.chars().next() {
                Some('A' | 'E' | 'I' | 'O' | 'U') => "an",
                _ => "a",
            };
            format!("Custom ({article} {name})")
        }
        None => "Custom".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gm_core::tick::TickRate;

    /// EQUIPMENT.md 2: a preset is its class; a build with a preset's whole kit in it
    /// is a custom build of that class; anything else is custom; nothing without content.
    #[test]
    fn a_build_is_named_by_the_preset_it_is_or_contains() {
        let pack = gm_core::sim::test_content::pack(TickRate::COMBAT);
        let ironclad = pack.builds[0].build.clone();
        assert_eq!(class_name(Some(&pack), &ironclad), "Ironclad");
        assert_eq!(class_name(None, &ironclad), "");
        // A point moved: no preset, so the body's name (BODIES.md 7.5); without a body,
        // the preset the kit contains, else custom.
        let mut heavier = ironclad.clone();
        heavier.attributes.str_ = heavier.attributes.str_.saturating_sub(1);
        heavier.attributes.con += 1;
        assert_eq!(class_name(Some(&pack), &heavier), "Brute");
        heavier.body = None;
        assert_eq!(class_name(Some(&pack), &heavier), "Custom (an Ironclad)");
        let mut other = ironclad.clone();
        other.body = None;
        other.frame = gm_core::vocab::ArchetypeFrame::Caster;
        assert_eq!(class_name(Some(&pack), &other), "Custom");
    }

    #[test]
    fn a_ban_ends_on_a_day_or_never() {
        assert_eq!(day(0).as_deref(), Some("1970-01-01"));
        assert_eq!(day(1_800_000_000).as_deref(), Some("2027-01-15"));
        assert_eq!(day(u64::MAX / 2), None);
    }
}
