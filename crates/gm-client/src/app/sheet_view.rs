//! My character's window in the app (CLIENT.md 4.5): what it is shown of the zone's body
//! (`SheetView`), its keys, and the travel of a change of build to the zone
//! (`character::BuildLink`).

use super::*;
use crate::character::{GearFacts, MyCharacter, SheetAction, SheetOut, SheetView, SkillCell, Tab};
use gm_core::build::{locked, opens};

/// What the window is shown beside the zone's own state.
pub(super) struct SheetFacts<'a> {
    pub name: &'a str,
    pub manifest: Option<&'a gm_model::manifest::Manifest>,
    /// The hub's pack: abilities are described from it (WORDS.md 3.6).
    pub hub_pack: Option<&'a ContentPack>,
    pub hands: crate::bag::Hands,
    pub gear: GearFacts<'a>,
    pub dock: Option<f32>,
}

/// One frame of the window, for the body `o` plays.
pub(super) fn sheet_frame<C: ui::Canvas>(
    sheet: &mut MyCharacter,
    o: &mut Online,
    ui: &mut Ui<'_, C>,
    facts: SheetFacts<'_>,
) -> SheetOut {
    let cells = skill_cells(o, facts.manifest, facts.hands);
    let (Some(c), Some(pack)) = (&o.client, &o.pack) else {
        return SheetOut::default();
    };
    let view = SheetView {
        pack,
        described: match facts.hub_pack {
            Some(hub) => (hub, crate::describe::RATE),
            None => (pack, o.rate),
        },
        name: facts.name,
        build: &c.sheet.build,
        worn: &o.worn,
        journey: o.journey.as_ref(),
        struck: false,
        alive: c.own_alive,
        // The one team zone there is: a change is worn there and not kept (MATRIX.md 25).
        costume: o.zone_name == "arena",
        hands: facts.hands,
        cells: &cells,
        gear: facts.gear,
        zone: &o.zone_name,
        goal: None,
        ways: false,
        dock: facts.dock,
        now: Instant::now(),
    };
    sheet.frame(ui, &view, &mut o.build_link)
}

/// The bar's cells as the Skills tab lists them: the HUD's own reading (`hotbar`), each
/// with its kind and its picture, and the cells not earned yet in their places.
fn skill_cells(
    o: &Online,
    manifest: Option<&gm_model::manifest::Manifest>,
    hands: crate::bag::Hands,
) -> Vec<SkillCell> {
    let (Some(c), Some(pack)) = (&o.client, &o.pack) else {
        return Vec::new();
    };
    let build = &c.sheet.build;
    let key_of = |index: Option<u16>| {
        index
            .and_then(|i| pack.abilities.get(i as usize))
            .map(|d| d.key.as_str())
    };
    let mut cells: Vec<SkillCell> = hud_view::hotbar(o)
        .into_iter()
        .filter(|cell| cell.count.is_none() || cell.ability != "-")
        .map(|cell| {
            use keys::Action;
            let is = |index: Option<u16>| key_of(index) == Some(cell.ability.as_str());
            let kind = match cell.action {
                Action::Second | Action::Weapon(2) => "second",
                Action::Guard => "guard",
                Action::Item(_) => "item",
                Action::Skill(_) if is(o.worn.signature) => "signature",
                Action::Skill(_) if is(o.worn.spell) => "spell",
                Action::Skill(_) if is(build.body_skill(pack)) => "skill",
                Action::Skill(_) => "spell",
                _ => "attack",
            };
            let icon = match kind {
                "item" => manifest
                    .and_then(|m| m.template(&cell.ability))
                    .and_then(|t| t.icon.clone()),
                _ => manifest
                    .and_then(|m| m.ability(&cell.ability))
                    .and_then(|a| a.icon.clone()),
            };
            SkillCell {
                cap: keys::cap(cell.action, hands.style, hands.platform),
                kind,
                key: cell.ability,
                name: cell.name,
                icon,
                locked: false,
                earned_at: None,
                count: cell.count.map(u32::from),
            }
        })
        .collect();
    // The cells not earned yet (SKILLS.md 5), until the HUD's bar lists them itself: the
    // second move after the attack, the weapon's skill and the signature after the
    // skills that are there.
    let fps = hands.style == gm_core::vocab::Mode::Fps;
    let waiting = [
        (
            o.worn.locked & locked::SECOND != 0,
            "second",
            Some(o.worn.secondary.unwrap_or(build.secondary)),
            opens::SECOND,
        ),
        // (The body's own skill, while a zone older than the ladder still locks it.)
        (
            o.worn.locked & locked::TRICK != 0,
            "skill",
            build.body_skill(pack),
            locked::TRICK,
        ),
        (
            o.worn.locked & locked::SPELL != 0 && o.worn.spell.is_some(),
            "spell",
            o.worn.spell,
            opens::SPELL,
        ),
        (
            build.body.is_some() && o.worn.essence.is_none(),
            "signature",
            None,
            opens::SIGNATURE,
        ),
    ];
    for (is_locked, kind, index, bit) in waiting {
        if !is_locked || cells.iter().any(|cell| cell.kind == kind) {
            continue;
        }
        let skills = cells
            .iter()
            .filter(|cell| matches!(cell.kind, "skill" | "spell" | "signature"))
            .count();
        let at = match kind {
            "second" => 1.min(cells.len()),
            _ => cells
                .iter()
                .position(|cell| cell.kind == "item")
                .unwrap_or(cells.len()),
        };
        let action = match (kind, fps) {
            ("second", true) => keys::Action::Weapon(2),
            ("second", false) => keys::Action::Second,
            _ => keys::Action::Skill(skills as u8 + 1),
        };
        let def = index.and_then(|i| pack.abilities.get(i as usize));
        let slot = match kind {
            "second" => "secondary",
            "skill" => "body",
            "spell" => "weapon",
            other => other,
        };
        cells.insert(
            at,
            SkillCell {
                cap: keys::cap(action, hands.style, hands.platform),
                kind,
                key: def.map_or_else(String::new, |d| d.key.clone()),
                name: def.map_or_else(
                    || {
                        gm_words::find("cell", slot, "name")
                            .unwrap_or("")
                            .to_string()
                    },
                    |d| crate::words::ability_name(&d.key, &d.ability.name),
                ),
                icon: def
                    .zip(manifest)
                    .and_then(|(d, m)| m.ability(&d.key))
                    .and_then(|a| a.icon.clone()),
                locked: true,
                earned_at: pack
                    .stages
                    .iter()
                    .find(|stage| stage.opens & bit != 0)
                    .map(|stage| stage.key.clone()),
                count: None,
            },
        );
    }
    cells
}

impl App {
    /// The character's, the gear's and the skills' keys: the window on that tab. With it
    /// up already, the tab's own key closes it and another's turns to its tab.
    pub(super) fn open_sheet_on(&mut self, tab: Tab) {
        if !self.online.as_ref().is_some_and(|o| o.client.is_some()) {
            return;
        }
        match &mut self.screens.character_page {
            Some(sheet) if sheet.tab == tab => {
                self.close_sheet();
                return;
            }
            Some(sheet) => {
                sheet.tab = tab;
                return;
            }
            None => {}
        }
        self.screens.character_page = Some(MyCharacter::on(tab));
        // The inventory keeps what the hub says is carried and worn, its own window
        // unseen until its key (a stall's or the storage's page gives way).
        let inventory = self
            .screens
            .bag
            .as_ref()
            .is_some_and(|b| b.page == crate::bag::Page::Inventory);
        if !inventory {
            self.screens.bag = self.owner().map(|(hub, session, character)| {
                let mut bag = Bag::inventory(hub, session, character, Instant::now());
                bag.show_grid = false;
                bag
            });
        }
        self.screens.menu = None;
        self.screens.smithy = None;
        self.screens.forge = None;
        self.screens.people = None;
        self.screens.close_gm();
        self.release_keys();
    }

    /// The window goes; and with it the inventory that was kept unseen for it.
    pub(super) fn close_sheet(&mut self) {
        self.screens.character_page = None;
        if self
            .screens
            .bag
            .as_ref()
            .is_some_and(|b| b.page == crate::bag::Page::Inventory && !b.show_grid)
        {
            self.screens.bag = None;
        }
    }

    /// Whose hands the window's key caps are for.
    pub(super) fn hands(&self) -> crate::bag::Hands {
        crate::bag::Hands {
            style: self.style(),
            platform: match self.pointer.fingers.seen {
                true => Platform::Touch,
                false => self.input.platform(),
            },
        }
    }

    /// What the window asked for; and, window or none, the next ask of a change of build
    /// goes to the zone when the zone will take it.
    pub(super) fn character_act(&mut self, out: SheetOut) {
        match out.action {
            SheetAction::None => {}
            SheetAction::Close => self.close_sheet(),
            // (No waypoint on main yet: the HUD's package brings it.)
            SheetAction::ShowWay(_) => {}
            SheetAction::Open(action) => {
                if let Some(key) = keys::screen_key(action) {
                    self.close_sheet();
                    self.screens.bag = None;
                    self.ui_key(key);
                }
            }
        }
        let Some(o) = &mut self.online else { return };
        let (Some(c), Some(pack)) = (&o.client, &o.pack) else {
            return;
        };
        let Some(body) = c.sheet.build.body_def(pack) else {
            return;
        };
        if let Some(choice) = o.build_link.poll(&body.key, Instant::now()) {
            o.net.send_control(FromClient::Respec(choice));
        }
    }
}
