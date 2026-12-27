//! gm-bot: a headless client. Runs the same prediction and interpolation code as gm-client
//! (`gm_net::client`) with a scripted behaviour instead of a human, and reports what it saw.
//! The brain is pure (`brain::Brain::think` over a view of the world), so the arena tests
//! drive it against `gm_core::sim::Zone` directly, without a network.
#![forbid(unsafe_code)]

pub mod bot;
pub mod brain;
pub mod court;
pub mod hub_flow;
pub mod journey;
pub mod lure;
pub mod raid;
pub mod stroll;
pub mod tester;
pub mod walk;
pub mod world;

pub mod aim;
pub use aim::AimModel;
pub use bot::{
    BotConfig, BotExit, BotReport, WalkReport, run_bot, run_bot_on_link, run_bot_web,
    run_bot_with_token,
};
pub use brain::{Behaviour, Brain, View};
pub use hub_flow::{HubFlowConfig, HubFlowReport, Newborn, run_hub_flow, run_newcomer_flow};
pub use journey::{JourneyReport, Newcomer};
pub use world::{Land, World};
