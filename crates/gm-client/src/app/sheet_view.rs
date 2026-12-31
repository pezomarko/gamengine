//! My character's window in the app (CLIENT.md 4.5): what it is shown of the zone's body
//! (`SheetView`), its keys, and the travel of a change of build to the zone
//! (`character::BuildLink`).

use super::*;
use crate::character::{GearFacts, MyCharacter, SheetAction, SheetOut, SheetView, SkillCell, Tab};

/// What the window is shown beside the zone's own state.
pub(super) struct SheetFacts<'a> {
    pub name: &'a str,
    pub manifest: Option<&'a gm_model::manifest::Manifest>,
    /// The hub's pack: abilities are described from it (WORDS.md 3.6).
    pub hub_pack: Option<&'a ContentPack>,
    pub hands: crate::bag::Hands,
    pub gear: GearFacts<'a>,
    pub dock: Option<f32>,
    /// The map's marks: how far the stage's place is, as the tracker says it.
    pub marks: &'a hud_view::HudMarks,
}

/// One frame of the window, for the body `o` plays.
pub(super) fn sheet_frame<C: ui::Canvas>(
    sheet: &mut MyCharacter,
    o: &mut Online,
    ui: &mut Ui<'_, C>,
    facts: SheetFacts<'_>,
) -> SheetOut {
    let cells = skill_cells(o, facts.manifest, facts.hands);
    // Where the tracker points, and how far: said on the stage's row past "here".
    let way =
        hud_view::way_now(o, facts.marks).and_then(|(stage, goal)| Some((stage, goal?.far()?)));
    let (Some(c), Some(pack)) = (&o.client, &o.pack) else {
        return SheetOut::default();
    };
    let lost: Vec<_> = pack.stages.iter().map(|s| o.stage_gone(pack, s)).collect();
    let on = |stage: &str| pack.stages.iter().position(|s| s.key == stage);
    let way = way.filter(|(stage, _)| on(stage).is_some_and(|i| lost[i].is_none()));
    let view = SheetView {
        pack,
        described: match facts.hub_pack {
            Some(hub) => (hub, crate::describe::RATE),
            None => (pack, o.rate),
        },
        name: facts.name,
        build: &c.sheet.build,
        worn: &o.worn,
        journey: o.hud.journey.as_ref(),
        struck: o.hud.struck,
        alive: c.own_alive,
        // The one team zone there is: a change is worn there and not kept (MATRIX.md 25).
        costume: o.zone_name == "arena",
        hands: facts.hands,
        cells: &cells,
        lent: o.practice.state.as_ref().and_then(crate::rack::lent_name),
        gear: facts.gear,
        zone: &o.zone_name,
        goal: way.as_ref().map(|(stage, far)| (stage.as_str(), *far)),
        lost: &lost,
        ways: true,
        dock: facts.dock,
        now: Instant::now(),
    };
    sheet.frame(ui, &view, &mut o.build_link)
}

/// The bar's cells as the Skills tab lists them: the HUD's own (`hud_view::shown_cells`:
/// what each key does, the cells not earned yet in their places and the stage that opens
/// each), with the cap of the hands that hold the window and the bundle's picture.
fn skill_cells(
    o: &Online,
    manifest: Option<&gm_model::manifest::Manifest>,
    hands: crate::bag::Hands,
) -> Vec<SkillCell> {
    let Some(pack) = &o.pack else {
        return Vec::new();
    };
    hud_view::shown_cells(o)
        .into_iter()
        .map(|cell| {
            let icon = match cell.kind {
                "item" => manifest
                    .and_then(|m| m.template(&cell.ability))
                    .and_then(|t| t.icon.clone()),
                _ => manifest
                    .and_then(|m| crate::goods::ability_picture(m, &cell.ability))
                    .map(str::to_string),
            };
            // (A locked cell whose ability is not known yet, the signature before the
            // Rite, has no key of the pack's.)
            let known = cell.kind == "item" || pack.abilities.iter().any(|d| d.key == cell.ability);
            SkillCell {
                // (Under fingers a cell is its own button: its picture is on the bar.)
                cap: match hands.platform {
                    keys::Platform::Touch => "",
                    platform => keys::cap(cell.action, hands.style, platform),
                },
                kind: cell.kind,
                locked: cell.locked(),
                count: cell.count.map(u32::from),
                key: if known { cell.ability } else { String::new() },
                name: cell.name,
                icon,
                earned_at: cell.earned_at,
            }
        })
        .collect()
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
        self.screens.rack = None;
        self.screens.people = None;
        self.screens.journey = None;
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

    /// What the game's words and caps name the keys of (MODES.md 18): a pad's controls
    /// where the pad was the hands' last, else the hands' own (`hands`). The screens' caps
    /// on things to press stay the keyboard's: they are its keys' promises (CLIENT.md 3).
    pub(super) fn words_platform(&self) -> Platform {
        #[cfg(not(target_arch = "wasm32"))]
        if self.pad.pad.named() {
            return Platform::Pad;
        }
        self.hands().platform
    }

    /// A pad holds something of the game, or walks: somebody is there (the lessons' clock).
    pub(super) fn pad_touched(&self) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        return !self.input.pad.held.is_empty() || self.input.pad.stick.is_some();
        #[cfg(target_arch = "wasm32")]
        false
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
            SheetAction::ShowWay(stage) => {
                self.close_sheet();
                self.lead_to(&stage);
            }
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
