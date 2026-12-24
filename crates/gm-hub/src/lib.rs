//! gm-hub: accounts, characters, the zone registry, entry tokens, handoff and persistence
//! (`docs/HUB.md`). Zones never touch the database; clients never talk to zones without a
//! ticket from here. The protocol, tokens and the connection live in `gm-hub-proto`.
#![forbid(unsafe_code)]

pub mod conduct;
pub mod db;
pub mod economy;
pub mod hands;
pub mod hub;
pub mod ladder;
pub mod models;
pub mod party;
pub mod rite;
pub mod starter;
pub mod words;

pub use db::Db;
pub use gm_hub_proto::{
    HUB_SERVER_NAME, HubClient, HubClientError, HubKey, TokenError, TokenVerifier, names, player,
    protocol, token,
};
pub use hub::{HubConfig, run, run_with_web};
pub use models::IngestMode;
