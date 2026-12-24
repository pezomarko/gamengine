//! The client's connection to a zone. Natively a small tokio runtime on its own thread drives
//! quinn; in the browser the page's event loop drives a `WebTransport` session (WEB.md 3.3).
//! Either way the frame talks to it through queues and never blocks on the network.

use gm_net::control::{FromZone, WebAddr};
use gm_words::{W, w};

#[cfg(not(target_arch = "wasm32"))]
mod native;
#[cfg(target_arch = "wasm32")]
pub use crate::web::net::NetClient;
#[cfg(not(target_arch = "wasm32"))]
pub use native::NetClient;

/// (`FromZone::Worn` carries the weapon's techniques since BODIES.md 3.8: a few hundred
/// bytes on an event seen once a wear; not worth a box.)
#[allow(clippy::large_enum_variant)]
pub enum NetEvent {
    Welcome {
        entity: u32,
        hz: u16,
        map: String,
        map_hash: u64,
    },
    Snapshot(Vec<u8>),
    Control(FromZone),
    Disconnected(Ended),
}

/// Why a connection to a zone ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ended {
    /// The zone would not have the character, or put it out: its own sentence, which is the
    /// words table's.
    Said(String),
    /// The connection itself: the transport's reason, for the log and no player.
    Lost(String),
}

impl Ended {
    /// What the log keeps.
    pub fn why(&self) -> &str {
        match self {
            Ended::Said(why) | Ended::Lost(why) => why,
        }
    }

    /// What a player reads: the zone's sentence as it was said, else that the connection is
    /// gone, or (`entered`: whether the zone had let the character in) that nobody answered.
    pub fn told(&self, entered: bool) -> &str {
        match self {
            Ended::Said(sentence) => sentence,
            Ended::Lost(_) if entered => w(W::SaidDisconnectedText),
            Ended::Lost(_) => w(W::SaidNoAnswerText),
        }
    }
}

/// The transport's reason as it comes (a string, a `?` on any of its errors).
impl<E: std::fmt::Display> From<E> for Ended {
    fn from(e: E) -> Ended {
        Ended::Lost(e.to_string())
    }
}

/// Where a zone is, for either transport: a ticket carries both (WEB.md 2.3).
#[derive(Clone, Debug, Default)]
pub struct ZoneAddr {
    /// The QUIC endpoint and the certificate to trust (native clients).
    pub addr: Option<std::net::SocketAddr>,
    pub cert_der: Vec<u8>,
    /// The WebTransport listener (browsers).
    pub web: Option<WebAddr>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use gm_words::lint;

    /// The transport's words are the log's; a player reads a sentence of the table, and the
    /// zone's own as the zone said it.
    #[test]
    fn a_connection_that_ended_is_told_in_a_sentence() {
        let lost = Ended::from("stream read failed: connection lost");
        assert_eq!(lost.why(), "stream read failed: connection lost");
        assert_eq!(lost.told(true), w(W::SaidDisconnectedText));
        assert_eq!(lost.told(false), w(W::SaidNoAnswerText));
        let said = Ended::Said(w(W::SaidKickedIdleText).to_string());
        assert_eq!(
            (said.why(), said.told(true)),
            (said.told(false), said.why())
        );
        let lists = lint::shipped();
        for told in [lost.told(true), lost.told(false), said.told(true)] {
            assert!(told.ends_with('.'), "{told:?}");
            assert!(lint::drawn(told, &lists).is_empty(), "{told:?}");
        }
    }
}
