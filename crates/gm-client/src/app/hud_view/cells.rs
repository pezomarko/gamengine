use super::*;

/// An item cell of the hotbar (LOOK.md 3.2): its key, what is set on it, how many are
/// carried, and its state: `using` (the sweep runs), `ready`, `empty` (nothing set, or
/// none carried: the cell is drawn bare).
pub(in crate::app) fn item_cells(o: &Online, c: &ClientState) -> Vec<HotbarCell> {
    let using = c.mover.using_item(c.tick);
    let progress = c.mover.use_progress(c.tick, c.rate.dt()).unwrap_or(1.0);
    (0..gm_core::sim::BAR_CELLS)
        .map(|i| {
            let template = o.bar.get(i).cloned().flatten();
            let count = c.mover.bar[i];
            let action = keys::Action::Item(i as u8 + 1);
            let (state, ready) = if using == Some(i as u8) {
                ("using", progress)
            } else if template.is_some() && count > 0 {
                ("ready", 1.0)
            } else {
                ("empty", 1.0)
            };
            HotbarCell {
                key: keys::cap(action, c.sheet.kit.mode, Platform::HERE),
                action,
                name: template
                    .as_deref()
                    .map_or_else(|| "-".to_string(), crate::words::item_name),
                ability: template.unwrap_or_else(|| "-".to_string()),
                state,
                ready,
                left_secs: 0.0,
                stage: 0,
                count: Some(count),
            }
        })
        .collect()
}

/// The hotbar's cells for the own body: what each key does and its state now. Every
/// cell is read from the kit (BODIES.md 7.4): the worn weapon's blow, the body skill
/// and the weapon's spell are in it, and not in the build's own lists.
pub(crate) fn hotbar(o: &Online) -> Vec<HotbarCell> {
    let (Some(c), Some(pack)) = (&o.client, &o.pack) else {
        return Vec::new();
    };
    // Every cell is the kit's slot (the body skill stands first among the actives,
    // BODIES.md 3.4, and is no row of the build's: read from the build, the cells after
    // it were each the next one's, so `3` showed the skill after it and did the skill,
    // 2026-10-19).
    let kit = &c.sheet.kit;
    let mut cells = Vec::new();
    for action in cell_actions(kit.mode) {
        use keys::Action;
        let slot = match action {
            Action::Attack | Action::Weapon(1) => kit.primary,
            Action::Second | Action::Weapon(2) => kit.secondary,
            Action::Weapon(_) => kit.knife,
            Action::Guard => kit.guard,
            Action::Skill(n) => kit.actives.get(n as usize - 1).copied().flatten(),
            _ => None,
        };
        cells.extend(hotbar_cell(c, pack, action, slot));
    }
    // The FPS mode (MODES.md 3.7): the weapon in hand is lit.
    if kit.mode == gm_core::vocab::Mode::Fps
        && let Some(held) = cells.get_mut(c.mover.held as usize)
        && held.state == "ready"
    {
        held.state = "active";
    }
    cells.extend(item_cells(o, c));
    cells
}

/// What the seven ability cells do, in the bar's order; the key each shows is the action
/// map's (`keys::cap`). The FPS mode (MODES.md 3.7): the three weapons, then the actives.
/// The other two: the weapon's blow, its second move, the guard, the actives.
pub(in crate::app) const fn cell_actions(mode: gm_core::vocab::Mode) -> [keys::Action; 7] {
    use keys::Action::{Attack, Guard, Second, Skill, Weapon};
    match mode {
        gm_core::vocab::Mode::Fps => [
            Weapon(1),
            Weapon(2),
            Weapon(3),
            Skill(1),
            Skill(2),
            Skill(3),
            Skill(4),
        ],
        _ => [
            Attack,
            Second,
            Guard,
            Skill(1),
            Skill(2),
            Skill(3),
            Skill(4),
        ],
    }
}

/// One cell of an ability: its key (the action map's for what the cell does), the ability
/// on the slot (the next stage's in a chain's window, MODES.md 4.3), and its state from
/// the predicted mover. Nothing for an empty slot. The ability's definition is the slot's
/// own (`AbilityId` is the pack's index plus one).
pub(super) fn hotbar_cell(
    c: &ClientState,
    pack: &ContentPack,
    action: keys::Action,
    slot: Option<u8>,
) -> Option<HotbarCell> {
    let kit = &c.sheet.kit;
    let now = c.tick;
    // The pack's row of the kit's ability: its id is its index and one (gm-content).
    let mut slot = slot? as usize;
    let mut def = kit.abilities.get(slot)?.id.0.saturating_sub(1) as usize;
    // A chain's window (MODES.md 4.3): the cell is the next stage's.
    let mut stage = 0;
    if let Some((from, next, _)) = c.mover.chain
        && from as usize == slot
    {
        let mut at = from;
        let mut n = 1u8;
        while at != next && n < 12 {
            match kit.chain_next.get(at as usize).copied().flatten() {
                Some(k) => {
                    at = k;
                    n += 1;
                }
                None => break,
            }
        }
        stage = n;
        slot = next as usize;
        def = kit.abilities[slot].id.0.saturating_sub(1) as usize;
    }
    let (ab, d) = (kit.abilities.get(slot)?, pack.abilities.get(def)?);
    let left = gm_core::sim::tick_delta(c.mover.cooldowns[slot], now).max(0) as f32;
    let whole = ab.cooldown.ticks.max(1) as f32;
    let ready = (1.0 - left / whole).clamp(0.0, 1.0);
    let elemental = kit.elemental.get(slot).copied().unwrap_or(false);
    let running = c
        .mover
        .script
        .as_ref()
        .is_some_and(|s| s.ability as usize == slot)
        // (The action mode's guard cell alone, as it was when the cell was told by its
        // `X`: the RPG mode's has never lit.)
        || (action == keys::Action::Guard
            && kit.mode == gm_core::vocab::Mode::Action
            && c.mover.guard != gm_core::sim::GuardState::None);
    let state = if running {
        "active"
    } else if elemental && c.mover.statuses.silenced() {
        "silenced"
    } else if left > 0.0 {
        "cooling"
    } else if c.mover.stamina < ab.cost.stamina as f32 || c.mover.focus < ab.cost.focus as f32 {
        "unaffordable"
    } else {
        "ready"
    };
    Some(HotbarCell {
        key: keys::cap(action, kit.mode, Platform::HERE),
        action,
        ability: d.key.clone(),
        name: crate::words::ability_name(&d.key, &d.ability.name),
        state,
        ready,
        left_secs: left * c.rate.dt(),
        stage,
        count: None,
    })
}
