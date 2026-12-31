//! The own gift let go (VOCABULARY.md 5.2, `Projectile::a_gift`): to whom it goes, by the rule
//! the zone has, and drawn from the hand on the tick the prediction lets it go.

use glam::Vec3;
use gm_core::sim::gift::{Mate, whom};
use gm_core::trace::CollisionWorld;
use gm_core::vocab::{Mode, Projectile};
use gm_net::client::ClientState;

use super::OWN;
use crate::fx::{Effects, Of, Side};
use crate::rpg::Body;

/// Whom the gift `p` of the own kit's `ability`, cast at `target` (0: nobody picked), goes to;
/// `None`: the caster keeps it.
fn goes_to(
    c: &ClientState,
    world: &dyn CollisionWorld,
    ability: u8,
    target: u32,
    bodies: &[Body],
) -> Option<u32> {
    let ab = c.sheet.kit.abilities.get(ability as usize)?;
    let look = (c.sheet.kit.mode != Mode::Rpg).then(|| c.mover.view_dir());
    let mates = bodies.iter().filter(|b| !b.enemy && !b.unhurt);
    let mates = mates.map(|b| Mate {
        id: b.id,
        centre: b.centre(),
    });
    whom(world, c.mover.eye(), look, ab.range, target, mates)
}

/// The caster keeps it: that is shown on him at `feet`, and it is `None`. Else who gets it.
pub(super) fn own_gift(
    effects: &mut Effects,
    c: &ClientState,
    world: &dyn CollisionWorld,
    (p, ability, target): (&Projectile, u8, u32),
    bodies: &[Body],
    feet: Vec3,
) -> Option<Option<u32>> {
    if !p.a_gift() {
        return None;
    }
    let to = goes_to(c, world, ability, target, bodies);
    if to.is_none() {
        let chest = crate::fx::chest_of(c.mover.crouched);
        effects.gift_kept(OWN, Of::Kit(ability), feet, chest, Side::Own);
    }
    Some(to)
}
