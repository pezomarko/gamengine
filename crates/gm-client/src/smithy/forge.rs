//! The forge (ITEMS.md 6.6): what it holds and does. How it is drawn is `forge_view`.

use super::forge_view::{Did, Picks, Slot, View, draw, wide};
use super::*;

/// The slots of a craft: a template's layers, with a gem twice (two gems at most).
const MAX_SLOTS: usize = 5;

/// The forge.
pub struct Forge {
    hub: Asks,
    /// `None` until the hub has said.
    templates: Option<Vec<CraftTemplate>>,
    template: usize,
    /// The parts of the inventory (and the purse); `None` until the hub has said.
    items: Option<Vec<ItemSummary>>,
    coin: Option<i64>,
    /// The part picked in the grid: one that could not go in.
    picked_part: Option<i64>,
    /// The slots of the picked template: a layer each, and the part in it.
    slots: Vec<(String, Option<i64>)>,
    /// What the slots would make, as the hub last said: the item and the fee; or why
    /// not, in the table's words.
    preview: Option<(ItemSummary, i64)>,
    why_not: Option<String>,
    /// The slots changed since the hub was last asked what they make.
    dirty: bool,
    notice: Notice,
    forging: Asked,
}

impl Forge {
    pub fn open(
        hub: &dyn HubApi,
        session: SessionId,
        character: CharacterId,
        _now: Instant,
    ) -> Forge {
        let mut f = Forge {
            hub: Asks::new(session, character),
            templates: None,
            template: NONE,
            items: None,
            coin: None,
            picked_part: None,
            slots: Vec::new(),
            preview: None,
            why_not: None,
            dirty: false,
            notice: Notice::default(),
            forging: Asked::default(),
        };
        f.hub.ask(hub, Ask::Wares, PlayerEcon::Smithy);
        f.hub.ask(hub, Ask::Inventory, PlayerEcon::Inventory);
        f
    }

    pub fn name(&self) -> &'static str {
        "forge"
    }

    /// The parts of the inventory: loose components, worn by nobody.
    fn parts(&self) -> Vec<ItemSummary> {
        self.items
            .as_ref()
            .map(|items| {
                items
                    .iter()
                    .filter(|i| i.template == "component" && i.place == PLACE_NONE)
                    .cloned()
                    .collect()
            })
            .unwrap_or_default()
    }

    /// The template picked, when the hub has said and one is.
    fn picked_template(&self) -> Option<&CraftTemplate> {
        self.templates.as_ref()?.get(self.template)
    }

    /// The slots a template has: its layers in the content's order, the gem twice.
    fn slots_of(t: &CraftTemplate) -> Vec<(String, Option<i64>)> {
        let mut slots = Vec::new();
        for layer in &t.layers {
            slots.push((layer.clone(), None));
            if layer == "gem" {
                slots.push((layer.clone(), None));
            }
        }
        slots.truncate(MAX_SLOTS);
        slots
    }

    /// The parts in the slots, in the slots' order.
    fn components(&self) -> Vec<i64> {
        self.slots.iter().filter_map(|(_, id)| *id).collect()
    }

    /// Another template: the slots are its, emptied.
    fn pick_template(&mut self, at: usize) {
        self.template = at;
        self.slots = self
            .picked_template()
            .map(Self::slots_of)
            .unwrap_or_default();
        self.preview = None;
        self.why_not = None;
        self.dirty = true;
    }

    /// What is being made, by its name.
    fn craft_name(&self) -> String {
        self.picked_template()
            .map_or(String::new(), |t| crate::words::item_name(&t.template))
    }

    /// The part `id` into the first free slot of its layer; `Err` with why not.
    fn place(&mut self, id: i64, layer: &str) -> Result<(), String> {
        if self.slots.iter().any(|(_, in_it)| *in_it == Some(id)) {
            return Ok(());
        }
        let free = |(l, in_it): &&mut (String, Option<i64>)| l == layer && in_it.is_none();
        if let Some((_, in_it)) = self.slots.iter_mut().find(free) {
            *in_it = Some(id);
            self.dirty = true;
            return Ok(());
        }
        let key = match self.slots.iter().any(|(l, _)| l == layer) {
            true => W::SaidForgeLayerFullText,
            false => W::SaidForgeNoLayerText,
        };
        let (item, layer) = (self.craft_name(), goods::layer_name(layer));
        Err(say(
            key,
            &[("item", (&item).into()), ("layer", layer.into())],
        ))
    }

    /// The part `id` into slot `at`, out of wherever it was; `Err` with why not.
    fn place_in(&mut self, id: i64, layer: &str, at: usize) -> Result<(), String> {
        let Some((want, _)) = self.slots.get(at) else {
            return Ok(());
        };
        if want != layer {
            return Err(w(W::SaidForgeWrongSlotText).to_string());
        }
        self.take_out(id);
        self.slots[at].1 = Some(id);
        self.dirty = true;
        Ok(())
    }

    /// The part `id` out of its slot, a part of the inventory again.
    fn take_out(&mut self, id: i64) {
        for (_, in_it) in &mut self.slots {
            if *in_it == Some(id) {
                *in_it = None;
                self.dirty = true;
            }
        }
    }

    fn clear(&mut self) {
        for (_, in_it) in &mut self.slots {
            *in_it = None;
        }
        self.preview = None;
        self.why_not = None;
        self.dirty = true;
    }

    /// The zone answered a forge. `Some`: this screen was not waiting for it; here is
    /// what to say of it where the game says such things.
    pub fn forged(&mut self, hub: &dyn HubApi, result: Result<i64, String>) -> Option<String> {
        if !self.forging.answered(0) {
            return Some(match result {
                Ok(_) => w(W::UiForgeLateOk).to_string(),
                Err(why) => not_done(W::UiForgeLateNo, &why),
            });
        }
        match result {
            Ok(_) => {
                let made = with_item(W::UiForgeForged, &self.craft_name());
                self.notice.say(made, false);
                self.clear();
                self.dirty = false;
            }
            Err(why) => self.notice.say(goods::heard(&why), true),
        }
        self.hub.ask(hub, Ask::Inventory, PlayerEcon::Inventory);
        None
    }

    /// The hub asked what the slots would make, when they changed and hold anything.
    fn preview_ask(&mut self, hub: &dyn HubApi) {
        if !std::mem::take(&mut self.dirty) {
            return;
        }
        let components = self.components();
        let Some(template) = self.picked_template().map(|t| t.template.clone()) else {
            return;
        };
        if components.is_empty() {
            self.preview = None;
            self.why_not = None;
            return;
        }
        self.hub.serial += 1;
        let n = self.hub.serial;
        self.hub.ask(
            hub,
            Ask::Preview(n),
            PlayerEcon::CraftView {
                template,
                components,
            },
        );
    }

    fn answers(&mut self) {
        let newest = self.hub.serial;
        for (what, answer) in self.hub.take() {
            match (what, answer) {
                (
                    Ask::Wares,
                    Ok(PlayerResponse::Econ(PlayerEconReply::Smithy { templates, .. })),
                ) => {
                    self.templates = Some(templates);
                    if self.template == NONE
                        && self.templates.as_ref().is_some_and(|t| !t.is_empty())
                    {
                        self.pick_template(0);
                    }
                }
                (
                    Ask::Inventory,
                    Ok(PlayerResponse::Econ(PlayerEconReply::Holder { coin, items })),
                ) => {
                    self.coin = Some(coin);
                    // A part that is gone (sold, stored, spent) is out of its slot too.
                    let ids: Vec<i64> = items.iter().map(|i| i.id).collect();
                    for (_, in_it) in &mut self.slots {
                        if in_it.is_some_and(|id| !ids.contains(&id)) {
                            *in_it = None;
                            self.dirty = true;
                        }
                    }
                    self.items = Some(items);
                }
                (Ask::Preview(n), answer) if n == newest => match answer {
                    Ok(PlayerResponse::Econ(PlayerEconReply::CraftView { item, fee })) => {
                        self.preview = Some((item, fee));
                        self.why_not = None;
                    }
                    Err(e) => {
                        self.preview = None;
                        self.why_not = Some(goods::refusal(&e));
                    }
                    Ok(_) => {}
                },
                (Ask::Preview(_), _) => {}
                (_, Err(e)) => self.notice.say(goods::refusal(&e), true),
                (_, Ok(_)) => {}
            }
        }
    }

    /// What the slots would make, in the hub's words made the table's; or why not; or what
    /// is still to be put in: a line to read first, the rest, and whether it is a refusal.
    fn told(&self) -> (String, String, bool) {
        let one = |key: W| (w(key).to_string(), String::new(), false);
        if let Some((item, _)) = &self.preview {
            let makes = with_item(W::UiForgeMakes, &goods::item_name(item));
            return (makes, goods::facts(item).join(w(W::RulesJoin)), false);
        }
        if let Some(why) = &self.why_not {
            // (Parts still to be put in are a hint, not a refusal.)
            let more = [W::SaidForgeNeedsText, W::SaidForgeRingNeedsText];
            return match more.iter().any(|k| w(*k) == why) {
                true => (why.clone(), String::new(), false),
                false => (String::new(), why.clone(), true),
            };
        }
        match self.picked_template() {
            None if self.templates.is_none() => Default::default(),
            None => one(W::UiForgePick),
            Some(_) if !self.components().is_empty() => one(W::UiForgeReading),
            // (A ring and a cape are built round a stone, not a core.)
            Some(t) if !t.layers.iter().any(|l| l == "core") => one(W::SaidForgeRingNeedsText),
            Some(_) => one(W::UiForgeNeed),
        }
    }

    /// The slots as they are drawn: a gem's by its number.
    fn slots_drawn(&self, looks: &ItemLooks<'_>, parts: &[ItemSummary]) -> Vec<Slot> {
        let gems = self.slots.iter().filter(|(l, _)| l == "gem").count();
        let mut gem = 0;
        self.slots
            .iter()
            .map(|(layer, in_it)| {
                let name = goods::layer_name(layer);
                let (key, name) = if layer == "gem" && gems > 1 {
                    gem += 1;
                    let args = [("layer", name.into()), ("n", Arg::Int(gem))];
                    (format!("gem_{gem}"), say(W::UiForgeGemN, &args))
                } else {
                    (layer.clone(), name.to_string())
                };
                let part = in_it.and_then(|id| parts.iter().find(|p| p.id == id));
                Slot {
                    key,
                    name,
                    thing: part.map(|p| goods::thing(looks, p, "")),
                }
            })
            .collect()
    }

    fn view(&self, looks: &ItemLooks<'_>, parts: &[ItemSummary], now: Instant) -> View {
        let slotted = self.components();
        let shown = parts.iter().filter(|p| !slotted.contains(&p.id));
        let things: Vec<SlotThing> = shown.map(|p| goods::thing(looks, p, "")).collect();
        let how = match &self.items {
            None => "",
            Some(_) if parts.is_empty() => w(W::UiForgeNoParts),
            Some(_) if things.is_empty() => w(W::UiForgeAllUsed),
            Some(_) => w(W::UiForgeHow),
        };
        let fee = self.preview.as_ref().map(|(_, fee)| *fee);
        let money = |key: W, coin: Option<i64>| {
            coin.map_or(String::new(), |c| {
                say(key, &[("coin", (&num::coin(c)).into())])
            })
        };
        let wait = !self.forging.free(now) || self.hub.waiting() || self.dirty;
        let wait = wait.then(|| w(W::UiForgeWhyWait).to_string());
        let make_off = match (&self.why_not, fee) {
            _ if slotted.is_empty() => Some(w(W::UiForgeWhyEmpty).to_string()),
            (Some(why), None) => Some(why.clone()),
            (_, None) => Some(w(W::UiForgeWhyWait).to_string()),
            (_, Some(fee)) => too_dear(W::UiForgeWhyCoin, fee, self.coin).or(wait),
        };
        let templates = self.templates.as_deref().unwrap_or_default();
        View {
            keys: templates.iter().map(|t| t.template.clone()).collect(),
            rows: templates
                .iter()
                .map(|t| {
                    let kind = match t.kind.as_str() {
                        "weapon" => w(W::KindWeapon),
                        "armour" => w(W::KindArmour),
                        "shield" => w(W::KindShield),
                        "trinket" => w(W::KindTrinket),
                        other => other,
                    };
                    vec![crate::words::item_name(&t.template), kind.to_string()]
                })
                .collect(),
            slots: self.slots_drawn(looks, parts),
            told: self.told(),
            fee: money(W::UiForgeFee, fee),
            have: money(W::UiForgeYouHave, self.coin),
            count: match &self.items {
                Some(_) => count(P::UiForgeParts, parts.len() as i64, &[]),
                None => String::new(),
            },
            things,
            how,
            said: match self.forging.waiting() {
                true => (w(W::UiForgeAsking).to_string(), ui::FAINT),
                false => self.notice.drawn(),
            },
            make_off,
            clear_off: slotted
                .is_empty()
                .then(|| w(W::UiForgeWhyClear).to_string()),
        }
    }

    /// A part was put somewhere: what is said of it.
    fn placed(&mut self, result: Result<(), String>) {
        match result {
            Ok(()) => {
                self.notice.clear();
                self.picked_part = None;
            }
            Err(why) => self.notice.say(why, true),
        }
    }

    /// What the person did with the parts, in order: a part clicked goes into its layer's
    /// slot; one dropped on a slot goes there; one dropped back on the grid comes out.
    fn moved(&mut self, did: &Did, parts: &[ItemSummary]) {
        let layer_of = |id: i64| {
            let part = parts.iter().find(|p| p.id == id)?;
            part.components.first().map(|(layer, _)| layer.clone())
        };
        if let Some(id) = did.clicked
            && let Some(layer) = layer_of(id)
        {
            let result = self.place(id, &layer);
            self.placed(result);
        }
        if let Some((at, id)) = did.dropped
            && let Some(layer) = layer_of(id)
        {
            let result = self.place_in(id, &layer, at);
            self.placed(result);
        }
        if let Some(id) = did.taken_out {
            self.take_out(id);
        }
    }

    /// One frame. `ui` was begun for `self.name()`.
    pub fn frame<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        hub: &dyn HubApi,
        looks: ItemLooks<'_>,
        now: Instant,
    ) -> ForgeAction {
        if self.forging.gave_up(now) {
            self.notice.say(w(W::SaidNoAnswerText), true);
        }
        let parts = self.parts();
        let v = self.view(&looks, &parts, now);
        let mut p = Picks {
            template: self.template,
            part: self.picked_part,
        };
        let tip = |t: &SlotThing| {
            let part = parts.iter().find(|p| p.id == t.id);
            part.map(goods::tip).unwrap_or_default()
        };
        let room = endless(wide(ui));
        let size = ui.dry_run(|ui| {
            draw(ui, room, &v, &mut p.clone(), &tip);
        });
        let title = (Style::Title, w(W::UiForgeTitle));
        let window = ui.window(&id!("forge"), around(ui, size), title, &[], &mut 0);
        ui.focus_default(&id!("forge.template"));
        let did = draw(ui, window.inner, &v, &mut p, &tip);
        self.picked_part = p.part;
        if p.template != self.template && p.template < v.rows.len() {
            self.pick_template(p.template);
        }
        self.moved(&did, &parts);
        if did.clear {
            self.clear();
            self.notice.clear();
        }
        if window.closed {
            return ForgeAction::Close;
        }
        let would = self.preview.as_ref().map(|(_, fee)| *fee);
        let template = self.picked_template().map(|t| t.template.clone());
        // (What the slots held when the button was drawn: nothing was moved since.)
        let components = self.components();
        self.preview_ask(hub);
        self.answers();
        match (did.make, would, template) {
            (true, Some(fee), Some(template)) => {
                self.forging.begin(0, now);
                self.notice.clear();
                ForgeAction::Forge {
                    template,
                    components,
                    fee,
                }
            }
            _ => ForgeAction::None,
        }
    }
}
