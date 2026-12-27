use super::*;
use gm_core::build::{locked, opens};
use gm_words::{W, say, w};

/// One cell of the hotbar (LOOK.md 3.2), as the HUD draws it and `--report` and the gate
/// read it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct HotbarCell {
    /// The cap of the key that does it (`keys::cap`), as the cell shows it.
    pub key: &'static str,
    /// What the cell does: what its key is bound to, and what a finger on it holds.
    pub action: keys::Action,
    /// The ability's key (an item cell: its template): what the report and the icons are
    /// found by. Never drawn.
    pub ability: String,
    /// What the cell says: the ability's or the item's name (WORDS.md 5.6).
    pub name: String,
    /// The kind of thing it is (`attack`, `second`, `guard`, `skill`, `spell`,
    /// `signature`, `item`): the glyph that stands in for a missing picture, and the
    /// cell's own name in the table (`cell.<kind>`).
    pub kind: &'static str,
    /// `ready`, `cooling`, `unaffordable`, `silenced`, `active`; `locked` for a cell not
    /// earned yet; an item's `using`, `ready`, `empty`.
    pub state: &'static str,
    /// Of the cooldown, 0 (just used) to 1 (ready).
    pub ready: f32,
    /// Seconds until ready, while cooling.
    pub left_secs: f32,
    /// The stage a chain's window has reached (MODES.md 4.3): 0 outside one, else 2, 3...
    pub stage: u8,
    /// An item cell (LOOK.md 3.2): how many of its stack are carried; `None` for an
    /// ability's cell.
    pub count: Option<u16>,
    /// A locked cell: the key of the stage whose pass opens it (`None`: no stage does).
    pub earned_at: Option<String>,
    /// Of the locked cells, the next to be earned: lit.
    pub next: bool,
    /// The bit of `opens` its unlocking is told by (0: none): a cell just opened is lit.
    pub opened_by: u8,
    /// Its picture's key, as the bundle's manifest names it (`HudFacts::read` asks).
    pub icon: Option<String>,
}

impl HotbarCell {
    pub(crate) fn locked(&self) -> bool {
        self.state == "locked"
    }

    /// Of a locked cell, a sentence: whose it is and where it is earned.
    pub(crate) fn why_locked(&self) -> String {
        let at = self.earned_at.as_deref().map(stage_place);
        let at = at.unwrap_or_default();
        if at.is_empty() {
            return w(W::CellstateLockedNow).to_string();
        }
        let stage = ("stage", at.as_str().into());
        // (The Essence's form is not known before the rite: its cell has no ability's name.)
        if self.opened_by == opens::SIGNATURE {
            return say(W::CellstateLockedSignature, &[stage]);
        }
        let ability = ("ability", self.name.as_str().into());
        say(W::CellstateLockedPress, &[ability, stage])
    }

    /// Whether the bar shows it: an item's cell only when something is set on it.
    pub(crate) fn shown(&self) -> bool {
        self.count.is_none() || self.ability != "-"
    }
}

/// An item cell of the hotbar (LOOK.md 3.2): its key, what is set on it, how many are
/// carried, and its state: `using` (the sweep runs), `ready`, `empty` (nothing set, or
/// none carried).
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
                kind: "item",
                state,
                ready,
                left_secs: 0.0,
                stage: 0,
                count: Some(count),
                earned_at: None,
                next: false,
                opened_by: 0,
                icon: None,
            }
        })
        .collect()
}

/// The kind of thing an action's cell holds, when the action alone says it.
const fn kind_of(action: keys::Action) -> &'static str {
    use keys::Action;
    match action {
        Action::Second | Action::Weapon(2) => "second",
        Action::Guard => "guard",
        Action::Skill(_) => "skill",
        _ => "attack",
    }
}

/// The hotbar's cells for the own body: what each key does and its state now, the cells
/// not earned yet in their places, then the items'. Every cell is read from the kit
/// (BODIES.md 7.4): the worn weapon's blow, the body skill and the weapon's spell are in
/// it, and not in the build's own lists.
pub(crate) fn hotbar(o: &Online) -> Vec<HotbarCell> {
    let (Some(c), Some(pack)) = (&o.client, &o.pack) else {
        return Vec::new();
    };
    // Every cell is the kit's slot (the body skill stands first among the actives,
    // BODIES.md 3.4, and is no row of the build's: read from the build, the cells after
    // it were each the next one's, so `3` showed the skill after it and did the skill,
    // 2026-10-19).
    let kit = &c.sheet.kit;
    let build = &c.sheet.build;
    let fps = kit.mode == gm_core::vocab::Mode::Fps;
    let mut cells = Vec::new();
    let mut skills = 0u8;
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
        let cell = hotbar_cell(c, pack, action, slot).map(|mut cell| {
            if let Action::Skill(_) = action {
                skills += 1;
                cell.kind = skill_kind(o, build, pack, &cell.ability);
                cell.opened_by = match cell.kind {
                    "spell" => opens::SPELL,
                    "signature" => opens::SIGNATURE,
                    _ => 0,
                };
            } else if cell.kind == "second" {
                cell.opened_by = opens::SECOND;
            }
            cell
        });
        match (cell, action) {
            (Some(cell), _) => cells.push(cell),
            // The second move not earned yet keeps its place.
            (None, Action::Second | Action::Weapon(2)) if o.worn.locked & locked::SECOND != 0 => {
                let index = o.worn.secondary.unwrap_or(build.secondary);
                cells.extend(locked_cell(
                    pack,
                    kit.mode,
                    action,
                    Some(index),
                    opens::SECOND,
                ));
            }
            _ => {}
        }
    }
    // The skills not earned yet, after the ones that are, in the ladder's order: the
    // body's own (until the ladder gives it from the start), the weapon's, the Essence's.
    let waiting = [
        (
            build.body_skill(pack),
            locked::TRICK,
            o.worn.locked & locked::TRICK != 0,
        ),
        (
            o.worn.spell,
            opens::SPELL,
            o.worn.locked & locked::SPELL != 0,
        ),
        (
            None,
            opens::SIGNATURE,
            build.body.is_some() && o.worn.essence.is_none(),
        ),
    ];
    for (index, bit, is_locked) in waiting {
        let there = index.is_some() || bit == opens::SIGNATURE;
        if !is_locked || !there || skills as usize >= gm_core::build::MAX_ACTIVES {
            continue;
        }
        skills += 1;
        cells.extend(locked_cell(
            pack,
            kit.mode,
            keys::Action::Skill(skills),
            index,
            bit,
        ));
    }
    // Bound without an Essence (a gun takes none): the rite is done, and the signature waits
    // for the altar alone (START.md 3.2).
    if o.hud.journey.as_ref().is_some_and(|j| j.bound) {
        let sleeps = |c: &&mut HotbarCell| c.locked() && c.opened_by == opens::SIGNATURE;
        for cell in cells.iter_mut().filter(sleeps) {
            cell.earned_at = Some(ALTAR.to_string());
        }
    }
    mark_next(pack, &mut cells);
    // The FPS mode (MODES.md 3.7): the weapon in hand is lit.
    if fps
        && let Some(held) = cells.get_mut(c.mover.held as usize)
        && held.state == "ready"
    {
        held.state = "active";
    }
    cells.extend(item_cells(o, c));
    cells
}

/// The cells the bar shows, in its order: `hotbar` without the item cells nothing is set
/// on. A finger's `Hot(n)` is the `n`th of these.
pub(crate) fn shown_cells(o: &Online) -> Vec<HotbarCell> {
    let mut cells = hotbar(o);
    cells.retain(HotbarCell::shown);
    cells
}

/// Where the signature of one who bound without an Essence is had: a place of the table's
/// (`place.altar`), not a stage.
pub(super) const ALTAR: &str = "altar";

/// What a skill's cell holds, by where its ability comes from: the body's own, the
/// weapon's spell, the Essence's form.
fn skill_kind(
    o: &Online,
    build: &gm_core::build::Build,
    pack: &ContentPack,
    key: &str,
) -> &'static str {
    let is = |index: Option<u16>| {
        index
            .and_then(|i| pack.abilities.get(i as usize))
            .is_some_and(|d| d.key == key)
    };
    if is(o.worn.signature) {
        "signature"
    } else if is(o.worn.spell) {
        "spell"
    } else if is(build.body_skill(pack)) {
        "skill"
    } else {
        "spell"
    }
}

/// A cell not earned yet: in its place, with the ability that will sit in it where that
/// is known (the Essence's form is chosen at the rite), and the stage that opens it.
fn locked_cell(
    pack: &ContentPack,
    mode: gm_core::vocab::Mode,
    action: keys::Action,
    index: Option<u16>,
    bit: u8,
) -> Option<HotbarCell> {
    let def = index.and_then(|i| pack.abilities.get(i as usize));
    let kind = match bit {
        opens::SECOND => "second",
        opens::SPELL => "spell",
        opens::SIGNATURE => "signature",
        _ => kind_of(action),
    };
    let stage = pack.stages.iter().find(|s| s.opens & bit != 0);
    Some(HotbarCell {
        key: keys::cap(action, mode, Platform::HERE),
        action,
        ability: def.map_or_else(|| kind.to_string(), |d| d.key.clone()),
        name: def.map_or_else(
            || cell_name(kind).to_string(),
            |d| crate::words::ability_name(&d.key, &d.ability.name),
        ),
        kind,
        state: "locked",
        ready: 0.0,
        left_secs: 0.0,
        stage: 0,
        count: None,
        earned_at: stage.map(|s| s.key.clone()),
        next: false,
        opened_by: bit,
        icon: None,
    })
}

/// The cell's own name (`Second move`, `Weapon skill`): the table's `cell.<slot>.name`.
pub(crate) fn cell_name(kind: &str) -> &'static str {
    let slot = match kind {
        "attack" => "primary",
        "second" => "secondary",
        "skill" => "body",
        "spell" => "weapon",
        other => other,
    };
    gm_words::find("cell", slot, "name").unwrap_or("")
}

/// Of the locked cells, the one whose stage comes first on the journey is the next.
fn mark_next(pack: &ContentPack, cells: &mut [HotbarCell]) {
    let place = |cell: &HotbarCell| {
        cell.earned_at
            .as_ref()
            .and_then(|key| pack.stages.iter().position(|s| &s.key == key))
    };
    let first = cells.iter().filter(|c| c.locked()).filter_map(place).min();
    for cell in cells.iter_mut().filter(|c| c.locked()) {
        cell.next = first.is_some() && place(cell) == first;
    }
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
        kind: kind_of(action),
        state,
        ready,
        left_secs: left * c.rate.dt(),
        stage,
        count: None,
        earned_at: None,
        next: false,
        opened_by: 0,
        icon: None,
    })
}
