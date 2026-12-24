use super::*;

/// Whose side a body is on (LOOK.md 3.7): the one answer the plates over the heads, the
/// frame of the one fought and the rings at the feet are all coloured by.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum BodySide {
    /// The own body, squad, party and team, and the party's companions.
    Friend,
    /// What fights: a creature, another team's body, whoever the own body is in a fight
    /// with now.
    Foe,
    /// Somebody of the town, a stranger, a stranger's companion.
    #[default]
    Neutral,
}

/// Whose side the body `id` of the team `its` (0: none) is on.
pub(crate) fn side_of(o: &Online, id: u32, its: u8) -> BodySide {
    let me = o.client.as_ref().map_or(0, |c| c.my_id);
    let of_party = |id: u32| {
        o.names.get(&id).is_some_and(|n| {
            o.kinds.get(&id) == Some(&BodyKind::Human) && o.social.party.contains(&n.0)
        })
    };
    let kind = o.kinds.get(&id);
    let ours = id == me
        || o.squad.iter().any(|m| m.id == id)
        || match kind {
            Some(BodyKind::Companion { owner }) => *owner == me || of_party(*owner),
            Some(BodyKind::Human) => of_party(id),
            _ => false,
        };
    // One of the town, that is spoken to and cannot be hurt (`npc`); a creature the pack
    // does not know is taken for one that fights.
    let creature = match (kind, &o.pack) {
        (Some(BodyKind::Creature { def }), Some(pack)) => {
            Some(pack.creatures.get(*def as usize).is_some_and(|d| d.npc))
        }
        (Some(BodyKind::Creature { .. }), None) => Some(false),
        _ => None,
    };
    judge(
        ours,
        (o.team, its),
        creature,
        o.hud.fought_now() == Some(id),
    )
}

/// `side_of` from what is known of the body: whether it is of the own squad or party; the
/// own team and its own; for a creature whether it is one of the town's; and whether the
/// own body is in a fight with it now.
pub(super) fn judge(
    ours: bool,
    (mine, its): (u8, u8),
    townsman: Option<bool>,
    fought: bool,
) -> BodySide {
    let teams = mine != 0 && its != 0;
    if ours || (teams && mine == its) {
        return BodySide::Friend;
    }
    match townsman {
        Some(true) => BodySide::Neutral,
        Some(false) => BodySide::Foe,
        None if teams || fought => BodySide::Foe,
        None => BodySide::Neutral,
    }
}

impl BodySide {
    /// The glow round the feet of the Classic style's target (MODES.md 5.5).
    pub(crate) fn glow(self) -> [f32; 3] {
        match self {
            BodySide::Foe => [1.0, 0.3, 0.2],
            BodySide::Friend => [0.45, 0.70, 1.0],
            BodySide::Neutral => [0.93, 0.90, 0.82],
        }
    }

    /// What its health is drawn in, over a head and in the frame of the one fought.
    pub(crate) fn health_ink(self) -> [f32; 4] {
        match self {
            BodySide::Foe => ui::HEALTH,
            BodySide::Friend | BodySide::Neutral => ui::GOOD,
        }
    }
}
