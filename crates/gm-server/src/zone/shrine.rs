//! The shrine (SKILLS.md 5): `E` beside a `gm_shrine` post, by the stall's rule of reach,
//! washes every harmful status off a living body. Always answered with a line. A stage whose
//! lesson it is (the Antechamber: `TrialDef::wash`) passes by it: `Director::washed`.
//!
//! A press on the run counts. The word for the zone overtakes the steps before it (a step
//! waits its turn among the body's inputs, a word does not), so a body its own client has at
//! the shrine is a few steps short of it here. Such a press waits for them, half a second at
//! most; only one from too far for that is refused at once.

use gm_net::control::{STALL_REACH, STALL_REACH_UP};

use super::words::{W, w};
use super::*;

/// How long a press waits for the steps before it.
const EARLY_MS: u32 = 500;
/// And how far short of its reach: what a running body (320 units a second) covers in that.
const EARLY_UNITS: f32 = 160.0;

impl Run {
    /// How far a living body is from being in reach of the nearest shrine, along the
    /// ground (0: in reach); `None`: no shrine on its own height, or no such body.
    fn short_of_a_shrine(&self, id: EntityId) -> Option<f32> {
        let p = self.zone.player(id).filter(|p| p.alive && !p.ghost)?;
        let feet = p.mover.mv.origin + Vec3::Z * Hull::Player.mins().z;
        let short = |&at: &Vec3| {
            if stall_in_reach(at.into(), feet.into()) {
                return Some(0.0);
            }
            let off = at - feet;
            (off.z.abs() <= STALL_REACH_UP).then(|| off.truncate().length() - STALL_REACH)
        };
        self.world
            .shrines
            .iter()
            .filter_map(short)
            .min_by(f32::total_cmp)
    }

    /// `ClientEvent::Shrine`.
    pub(super) fn on_shrine(&mut self, id: EntityId) {
        let short = self.short_of_a_shrine(id);
        if short.is_some_and(|by| by > 0.0 && by <= EARLY_UNITS) {
            let until = self.zone.tick.wrapping_add(self.rate.ms_to_ticks(EARLY_MS));
            self.early_presses.entry(id).or_insert(until);
        } else {
            self.wash(id);
        }
    }

    /// Once a tick, when the bodies have moved: the presses whose steps have come, and
    /// those that have waited long enough.
    pub(super) fn early_presses(&mut self) {
        if self.early_presses.is_empty() {
            return;
        }
        let now = self.zone.tick;
        let due = |&(&id, &until): &(&EntityId, &gm_core::tick::Tick)| {
            gm_core::sim::tick_delta(now, until) >= 0
                || self.short_of_a_shrine(id).is_none_or(|by| by <= 0.0)
        };
        let due: Vec<EntityId> = self
            .early_presses
            .iter()
            .filter(due)
            .map(|(&id, _)| id)
            .collect();
        for id in due {
            self.early_presses.remove(&id);
            self.wash(id);
        }
    }

    /// The press itself, where the body stands now.
    fn wash(&mut self, id: EntityId) {
        let here = self.short_of_a_shrine(id) == Some(0.0);
        let text = match self.zone.player_mut(id).filter(|p| p.alive && !p.ghost) {
            None => w(W::SaidNotNowText),
            Some(_) if !here => w(W::SaidShrineFarText),
            Some(p) => {
                let took = p.mover.statuses.cleanse();
                let owed = self.director.washed(&self.zone, id, took);
                w(match (owed, took) {
                    (true, _) => W::SaidShrineOwedText,
                    (_, true) => W::SaidShrineDoneText,
                    _ => W::SaidShrineCleanText,
                })
            }
        };
        if let Some(session) = self.sessions.get(&id) {
            session.send_control(FromZone::ChatFrom {
                from: 0,
                text: text.to_string(),
            });
        }
    }
}
