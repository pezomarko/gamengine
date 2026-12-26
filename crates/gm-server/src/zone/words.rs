//! What the zone says to a player about the start phase (START.md 6): every sentence of
//! the journey's requests that reaches a screen, in one place, so that the words pass
//! and the lint of machine language have one file to read. Where a message carries
//! facts (`TrialResult` and its `TrialFailure`, `Death` and its `Advice`, `Unlocked`) the
//! client words them and nothing is said here; these are for the messages that carry a
//! sentence (a `RespecResult`, a refusal of `Practice` or `Rite`, a line of the zone).

/// A pass the hub could not be given (START.md 5): the fight was won and is not on the
/// books. `name`: the trial's.
pub fn pass_not_recorded(name: &str) -> String {
    said(W::SaidPassNotRecordedText, &[("stage", name.into())])
}

// ---------- the words table (WORDS.md 7.4) ----------
//
// The zone's sentences come from the table the client draws from: `w(W::Said…)` for one
// that stands as it is, `said` for one with facts in it.

use gm_hub_proto::protocol::HubError;

pub use gm_words::{W, w};

/// What a traveller is told whom the hub does not let through to `zone` (HUB.md 3.3).
pub fn travel(zone: &str, why: &HubError) -> String {
    let place = gm_content::words::place(zone);
    let of = |key: W| said(key, &[("place", (&place).into())]);
    match why {
        HubError::Invalid(why) => why.clone(),
        HubError::Full => of(W::SaidTravelFullText),
        // Any one of the trials it names opens it (COMPANIONS.md 11): the stages of the
        // journey by their names.
        HubError::Locked(trials) => {
            let stages: Vec<String> = trials
                .split(" or ")
                .filter_map(|trial| gm_words::find("stage", trial, "name"))
                .map(gm_words::in_sentence)
                .collect();
            if stages.is_empty() {
                return of(W::SaidTravelLockedText);
            }
            let stage = gm_words::joined(&stages, W::ListOr);
            let args = [("place", (&place).into()), ("stage", (&stage).into())];
            said(W::SaidTravelLockedStageText, &args)
        }
        HubError::Closing { secs } => {
            let time = gm_words::num::secs(secs.saturating_mul(1000));
            let place = gm_words::in_sentence(&place);
            let args = [("place", (&place).into()), ("time", (&time).into())];
            said(W::SaidTravelClosingText, &args)
        }
        HubError::Busy => w(W::SaidTryAgainText).to_string(),
        // The hub has the character on its way already.
        HubError::Unauthorized => w(W::SaidBetweenPlacesText).to_string(),
        _ => of(W::SaidTravelClosedText),
    }
}

/// A sentence of the table with its facts.
pub fn said(key: W, args: &[(&str, gm_words::Arg<'_>)]) -> String {
    gm_words::say(key, args)
}

/// A sentence of the table and the reason after it, which is one as well.
pub fn because(lead: W, why: &str) -> String {
    format!("{} {why}", w(lead))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reason_follows_its_sentence() {
        assert_eq!(
            because(W::SaidTradeNotOpenedText, w(W::SaidTradeSelfText)),
            "The trade did not open. You cannot trade with yourself."
        );
        assert_eq!(
            said(W::SaidTradeAskedText, &[("who", "Ana".into())]),
            "You asked Ana to trade."
        );
    }

    #[test]
    fn a_traveller_is_told_why_the_way_is_shut() {
        let told = |zone: &str, why: HubError| travel(zone, &why);
        assert_eq!(
            told("arena", HubError::Locked("warden or rite".into())),
            "The Arena opens after the Warden or the Rite."
        );
        assert_eq!(
            told("dungeon", HubError::Locked("yard".into())),
            "The Dungeon opens after the Yard."
        );
        assert_eq!(
            told("arena", HubError::Locked("trust tier 2".into())),
            "The Arena is locked to this character."
        );
        assert_eq!(
            told("arena", HubError::Full),
            "The Arena is full. Try again in a moment."
        );
        assert_eq!(
            told("arena", HubError::NotFound),
            "The Arena is not open right now. Try again in a moment."
        );
        assert_eq!(
            told("dungeon", HubError::Closing { secs: 125 }),
            "A raid has just ended in the Dungeon. It opens new in 2 min 5 s, or sooner."
        );
        assert_eq!(told("arena", HubError::Invalid("So.".into())), "So.");
    }

    /// The source without what a player never reads: comments, and what is inside a
    /// call of a log macro or an `expect`.
    fn spoken(source: &str) -> String {
        let code: String = source
            .lines()
            .map(|line| line.split("//").next().unwrap_or(""))
            .collect::<Vec<_>>()
            .join("\n");
        let mut out = String::new();
        let mut rest = code.as_str();
        let quiet = [
            "info!(", "warn!(", "debug!(", "error!(", "trace!(", "bail!(", ".expect(",
        ];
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

    /// The files the sweep has been through say nothing of their own: no string of three
    /// words or more is left in them (WORDS.md 7.4). A file joins the list when its
    /// sentences have moved to the table; the list only grows.
    #[test]
    fn the_swept_files_say_only_what_the_table_says() {
        let zone = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/zone");
        // What a closed connection carries as its reason is the transport's, and the
        // client's to word (`said.disconnected`).
        let transport = ["malformed datagrams"];
        for file in [
            "market",
            "smithy",
            "social",
            "conduct",
            "step",
            "shrine",
            "build",
            "arrivals",
            "order",
            "travel",
            "raid",
            "practice",
            "rite",
            "minds",
            "../hub_link",
        ] {
            let source = std::fs::read_to_string(zone.join(format!("{file}.rs"))).unwrap();
            // (A file's own tests say what they like.)
            let source = source.split("#[cfg(test)]").next().unwrap();
            for quoted in spoken(source).split('"').skip(1).step_by(2) {
                let words = quoted.split(' ').filter(|w| w.len() > 1).count();
                assert!(
                    words < 3 || transport.contains(&quoted),
                    "zone/{file}.rs still says {quoted:?} itself"
                );
            }
        }
    }
}
