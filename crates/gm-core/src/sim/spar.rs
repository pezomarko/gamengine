//! A sparring partner in the simulation (START.md 5, the Yard): a creature that teaches one body
//! at a time. The director says what its manners are this tick (`Zone::set_sparring`); here they
//! are kept: whose blows it takes, whom its own touch, and that neither ever kills.

use super::zone::Zone;
use crate::vocab::EntityId;

/// What a sparring partner does and suffers otherwise than a creature that is out to kill. No
/// blow fells it: it stands on with its last point of health.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sparring {
    /// Whom it fights, with that body's companions: its blows touch nobody else, and nobody
    /// else's do anything to it. Empty: nobody yet.
    pub pupil: Vec<EntityId>,
    /// With no pupil: whose blows do nothing to it (who has another thing to learn first).
    pub refuses: Vec<EntityId>,
    /// It is on its knee: nobody's do.
    pub rests: bool,
    /// The share of a body's whole health its blows leave it (0..=1).
    pub spares: f32,
}

impl Sparring {
    /// Whether a blow of `attacker`'s does anything to it.
    pub fn takes(&self, attacker: EntityId) -> bool {
        !self.rests
            && if self.pupil.is_empty() {
                !self.refuses.contains(&attacker)
            } else {
                self.pupil.contains(&attacker)
            }
    }
}

impl Zone {
    /// `id` spars from now on, by these manners; `None`: a creature like any other.
    pub fn set_sparring(&mut self, id: EntityId, manners: Option<Sparring>) {
        if let Some(p) = self.player_mut(id) {
            p.sparring = manners;
        }
    }

    /// Whether `target` is a sparring partner that takes nothing from `attacker` now.
    pub(super) fn refused(&self, attacker: EntityId, target: EntityId) -> bool {
        self.player(target)
            .and_then(|t| t.sparring.as_ref())
            .is_some_and(|s| !s.takes(attacker))
    }

    /// The least health a blow of `attacker`'s leaves `target` (0: it may kill): a sparring
    /// partner's last point, and the share that its own blows spare.
    pub(super) fn floor_of(&self, attacker: EntityId, target: EntityId) -> i32 {
        let spares = |a: &super::Player| a.sparring.as_ref().map_or(0.0, |s| s.spares);
        match (self.player(target), self.player(attacker)) {
            (Some(t), _) if t.sparring.is_some() => 1,
            (Some(t), Some(a)) => (spares(a) * t.max_health() as f32).ceil() as i32,
            _ => 0,
        }
    }
}
