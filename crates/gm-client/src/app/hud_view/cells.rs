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
            let (state, ready) = if using == Some(i as u8) {
                ("using", progress)
            } else if template.is_some() && count > 0 {
                ("ready", 1.0)
            } else {
                ("empty", 1.0)
            };
            HotbarCell {
                key: BAR_KEYS[i],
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
    let mut cell = |key: &'static str, slot: Option<u8>| {
        cells.extend(hotbar_cell(c, pack, key, slot));
    };
    let keys = cell_keys(kit.mode);
    if kit.mode == gm_core::vocab::Mode::Fps {
        // The FPS mode (MODES.md 3.7): the three weapons, the one in hand lit, then the
        // actives on 4 to 7.
        cell(keys[0], kit.primary);
        cell(keys[1], kit.secondary);
        cell(keys[2], kit.knife);
        for (i, key) in keys[3..].iter().enumerate() {
            cell(key, kit.actives.get(i).copied().flatten());
        }
        if let Some(held) = cells.get_mut(c.mover.held as usize)
            && held.state == "ready"
        {
            held.state = "active";
        }
        cells.extend(item_cells(o, c));
        return cells;
    }
    cell(keys[0], kit.primary);
    cell(keys[1], kit.secondary);
    cell(keys[2], kit.guard);
    for (i, key) in keys[3..].iter().enumerate() {
        cell(key, kit.actives.get(i).copied().flatten());
    }
    cells.extend(item_cells(o, c));
    cells
}

/// The keys of the seven ability cells, in the bar's order. The FPS mode (MODES.md 3.7):
/// the three weapons, then the actives on 4 to 7. The RPG mode (MODES.md 5.5): the kit on
/// 1 to 6, the guard on Shift (Ctrl in a browser, WEB.md 3.4). The action mode: the two
/// buttons, the guard, the actives.
pub(in crate::app) fn cell_keys(mode: gm_core::vocab::Mode) -> [&'static str; 7] {
    match mode {
        gm_core::vocab::Mode::Fps => ["1", "2", "3", "4", "5", "6", "7"],
        gm_core::vocab::Mode::Rpg => ["1", "2", SHIFT_PART_KEY, "3", "4", "5", "6"],
        gm_core::vocab::Mode::Action => ["LMB", "RMB", "X", "1", "2", "3", "4"],
    }
}

/// One cell of an ability: the key, the ability on the slot (the next stage's in a
/// chain's window, MODES.md 4.3), and its state from the predicted mover. Nothing for
/// an empty slot. The ability's definition is the slot's own (`AbilityId` is the pack's
/// index plus one).
pub(super) fn hotbar_cell(
    c: &ClientState,
    pack: &ContentPack,
    key: &'static str,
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
        || (key == "X" && c.mover.guard != gm_core::sim::GuardState::None);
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
        key,
        ability: d.key.clone(),
        state,
        ready,
        left_secs: left * c.rate.dt(),
        stage,
        count: None,
    })
}
