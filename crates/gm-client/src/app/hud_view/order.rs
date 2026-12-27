use super::*;
use crate::notice::Tone;
use gm_net::control::Returning;
use gm_words::order;
use std::time::Duration;

/// The journey's order (START.md 5, "In order") as this client knows it: the creatures the
/// zone said are on their way back, and a fight of its own that was thrown away.
#[derive(Default)]
pub(crate) struct OrderState {
    /// What the zone said of a room's creatures, and when.
    pub returning: Option<(Returning, Instant)>,
    /// When a fight of its own was thrown away (`EncounterState::Reset`).
    pub again: Option<Instant>,
}

/// The pale sheet at the edge of a room that was shut to one body has no caller since the
/// dungeon has doors (2026-12-26); it goes with the rest of that line (`fx.rs`, whose own
/// test still draws it).
const _: fn(&mut crate::fx::FxMesh, &Aabb, Vec3, f32) = crate::fx::ward;

/// The tracker says that the fight begins again from nothing for this long.
const AGAIN_FOR: Duration = Duration::from_secs(15);

impl OrderState {
    /// What the tracker says under the task: when the enemies of the stage's room are back.
    pub(super) fn notes(&self) -> Vec<String> {
        let own = self.returning.as_ref().filter(|(r, _)| r.who.is_empty());
        let back = own.map(|(r, since)| {
            let gone = since.elapsed().as_millis().min(u128::from(u32::MAX)) as u32;
            order::back_in(r.in_ms.saturating_sub(gone))
        });
        let again = self.again.filter(|at| at.elapsed() < AGAIN_FOR);
        let again = again.map(|_| order::from_nothing().to_string());
        again.into_iter().chain(back).collect()
    }
}

impl Online {
    /// Whether an encounter is the fight of the stage this character stands at, and one
    /// whose beginning again is said.
    pub(in crate::app) fn is_of_the_stage(&self, encounter: &str) -> bool {
        let (Some(pack), Some(journey)) = (&self.pack, &self.hud.journey) else {
            return false;
        };
        let Some((_, stage)) = pack.current_stage(&journey.passed) else {
            return false;
        };
        let fights =
            |t: &gm_core::trial::TrialDef| t.key == stage.trial && t.encounter == encounter;
        pack.trials.iter().any(fights) && order::again(&stage.key, false).is_some()
    }
}

impl App {
    /// `FromZone::Returning`: the creatures of the room the own body stands in are on their
    /// way back before their time: for this character, or for somebody else in it.
    pub(in crate::app) fn on_returning(&mut self, news: Option<Returning>) {
        let Some(o) = self.online.as_mut() else {
            return;
        };
        let said = news
            .as_ref()
            .map(|r| order::returns(&r.stage, &r.who, r.bare));
        o.hud.order.returning = news.map(|r| (r, Instant::now()));
        if let Some(said) = said {
            self.toast_here("room_returns", Tone::Plain, said);
        }
    }
}
