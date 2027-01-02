//! `E` pressed on the run. The word for the zone overtakes the steps before it (a step waits
//! its turn among the body's inputs, a word does not), so a body its own client has at the
//! shrine, at the altar or at a quest's place (TB-309) is a few steps short of it here. Such a press waits for them, half
//! a second at most; one from too far for that is answered at once, as it always was. (Until
//! 2026-12-24 both were told "Walk up to the ... first." with the prompt on the screen.)

use gm_net::control::{STALL_REACH, STALL_REACH_UP};

use super::*;

/// How long a press waits for the steps before it.
const EARLY_MS: u32 = 500;
/// And how far short of its reach: what a running body (320 units a second) covers in that.
const EARLY_UNITS: f32 = 160.0;

/// What `E` asks of the zone where the body stands, by the stall's rule of reach.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Press {
    Shrine,
    Altar,
    /// A place where a quest's thing is taken: the map's `gm_goal` by its number (TB-309).
    Take(u8),
}

impl Run {
    /// How far a living body is from being in reach of the nearest post `press` is for,
    /// along the ground (0: in reach); `None`: none on its own height, or no such body.
    pub(super) fn short_of(&self, id: EntityId, press: Press) -> Option<f32> {
        let posts: &[Vec3] = match press {
            Press::Shrine => &self.world.shrines,
            Press::Altar => &self.world.altars,
            Press::Take(place) => match self.world.goals.get(usize::from(place)) {
                Some(goal) => std::slice::from_ref(&goal.origin),
                None => &[],
            },
        };
        let p = self.zone.player(id).filter(|p| p.alive && !p.ghost)?;
        let feet = p.mover.mv.origin + Vec3::Z * Hull::Player.mins().z;
        let short = |&at: &Vec3| {
            if stall_in_reach(at.into(), feet.into()) {
                return Some(0.0);
            }
            let off = at - feet;
            (off.z.abs() <= STALL_REACH_UP).then(|| off.truncate().length() - STALL_REACH)
        };
        posts.iter().filter_map(short).min_by(f32::total_cmp)
    }

    /// Whether a press came before its steps: it is kept, and made when the body is there.
    pub(super) fn early(&mut self, id: EntityId, press: Press) -> bool {
        let early = self
            .short_of(id, press)
            .is_some_and(|by| by > 0.0 && by <= EARLY_UNITS);
        if early {
            let until = self.zone.tick.wrapping_add(self.rate.ms_to_ticks(EARLY_MS));
            self.early_presses.entry((id, press)).or_insert(until);
        }
        early
    }

    /// Once a tick, when the bodies have moved: the presses whose steps have come, and
    /// those that have waited long enough.
    pub(super) fn early_presses(&mut self) {
        let now = self.zone.tick;
        let due: Vec<(EntityId, Press)> = self
            .early_presses
            .iter()
            .filter(|&(&(id, press), &until)| {
                gm_core::sim::tick_delta(now, until) >= 0
                    || self.short_of(id, press).is_none_or(|by| by <= 0.0)
            })
            .map(|(&key, _)| key)
            .collect();
        for (id, press) in due {
            self.early_presses.remove(&(id, press));
            match press {
                Press::Shrine => self.wash(id),
                Press::Altar => self.show_card(id),
                Press::Take(place) => self.take_at(id, place),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zone::practice::tests::a_yard;
    use gm_core::vocab::Mode;

    /// A press at the altar a few steps early is made when the body is there, once; one that
    /// never gets there is answered after half a second; one from far is no early one.
    #[tokio::test]
    async fn a_press_waits_for_its_steps_and_no_longer_than_that() {
        let (mut run, id) = a_yard(true, "soldier", Mode::Action, "sword");
        let here = run.zone.player(id).unwrap().mover.mv.origin;
        let stands = |run: &mut Run, by: f32| {
            run.zone.player_mut(id).unwrap().mover.mv.origin = here + Vec3::Y * by;
        };
        let altar = Press::Altar;
        assert_eq!(run.short_of(id, altar), Some(0.0));
        assert!(!run.early(id, altar), "in reach: made at once");
        // Where the reach ends, going away along y; and twenty units past it.
        let edge = (0..400).map(|y| y as f32);
        let edge = edge.take_while(|&y| {
            stands(&mut run, y);
            run.short_of(id, altar) == Some(0.0)
        });
        let edge = edge.last().unwrap();
        stands(&mut run, edge + 20.0);
        assert!(run.early(id, altar) && run.early(id, altar));
        run.early_presses();
        assert_eq!(run.early_presses.len(), 1, "it waits, once");
        stands(&mut run, edge);
        run.early_presses();
        assert!(run.early_presses.is_empty(), "made when it is there");

        stands(&mut run, edge + 20.0);
        assert!(run.early(id, altar));
        run.zone.tick += run.rate.ms_to_ticks(EARLY_MS) - 1;
        run.early_presses();
        assert_eq!(run.early_presses.len(), 1);
        run.zone.tick += 1;
        run.early_presses();
        assert!(run.early_presses.is_empty(), "answered: it is not coming");

        stands(&mut run, edge + EARLY_UNITS + 20.0);
        assert!(!run.early(id, altar), "too far for any step on its way");
    }
}
