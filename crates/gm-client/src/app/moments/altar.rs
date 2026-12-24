//! The rite's moments (START.md 3.2): the altar's key, the hub's card, the asking, and the
//! banner once it is done.

use super::*;

impl App {
    /// What `E` does at an altar within reach: the rite, or for one bound without an Essence
    /// its waking; nothing for one who has done both.
    pub(in crate::app) fn altar_does(&self) -> Option<W> {
        if !self.in_reach(self.altars.iter().copied()) {
            return None;
        }
        let awake = self
            .online
            .as_ref()
            .is_some_and(|o| o.worn.essence.is_some());
        match self.journey().is_some_and(|j| j.bound) {
            false => Some(W::UseAltar),
            true if !awake => Some(W::RiteWakePrompt),
            true => None,
        }
    }

    /// `E` at an altar: the hub's card is asked for.
    pub(in crate::app) fn ask_altar(&mut self) {
        if let Some(o) = &mut self.online {
            o.net.send_control(FromClient::Altar);
        }
    }

    /// The card's gold button: the rite is performed, or refused (`FromZone::Rite`).
    pub(super) fn bind(&mut self, item: Option<i64>) {
        if let Some(o) = &mut self.online {
            o.net.send_control(FromClient::Bind { item });
        }
        let weapon = self
            .screens
            .cards
            .rite()
            .and_then(|(_, facts)| facts.forms.iter().find(|f| Some(f.item) == item))
            .map(|f| f.weapon.clone())
            .unwrap_or_default();
        self.screens.moments.bound = Some((None, weapon));
    }

    /// `FromZone::Rite`: the card, or why there is none. A refusal of what the card asked
    /// for is said on it; any other is a line.
    pub(in crate::app) fn on_rite(&mut self, answer: Result<RiteCard, String>) {
        let card = match answer {
            Ok(card) => card,
            Err(why) => {
                let why = crate::goods::heard(&why);
                match self.screens.cards.rite() {
                    Some((_, facts)) => facts.refuse(why),
                    None => self.toast("rite", Tone::Bad, why),
                }
                return;
            }
        };
        // Bound, and nothing left to wake.
        if card.bound && (card.essence.is_some() || card.forms.is_empty()) {
            let line = match card.essence {
                Some(_) => w(W::SaidRiteDoneText),
                None => w(W::RiteNoWeapon),
            };
            self.toast("rite", Tone::Plain, line);
            return;
        }
        if !card.ready {
            let line = self.rite_missing();
            self.toast("rite", Tone::Bad, line);
            return;
        }
        let Some(facts) = self.rite_facts(&card) else {
            return;
        };
        // Asked again while a card is up: the newer one says how things stand.
        if let Some((before, _)) = self.screens.cards.rite() {
            self.screens.notices.answer(before);
            self.screens.cards.forget(before);
        }
        let card = self.screens.notices.card("rite", CARD_RITE, "");
        self.screens
            .cards
            .hold(card, cards::Body::Rite(Box::new(facts)));
    }

    /// Why the rite cannot be performed yet: the first stage before it not passed.
    fn rite_missing(&self) -> String {
        let pack = self.online.as_ref().and_then(|o| o.pack.as_ref());
        let stage = pack
            .and_then(|pack| pack.current_stage(self.passed()))
            .map(|(_, s)| find("stage", &s.key, "name").unwrap_or(&s.name).to_string())
            .unwrap_or_default();
        let stage = match stage.strip_prefix("The ") {
            Some(rest) => format!("the {rest}"),
            None => stage,
        };
        say(W::RiteNotReady, &[("stage", stage.as_str().into())])
    }

    fn rite_facts(&self, card: &RiteCard) -> Option<rite::Facts> {
        let o = self.online.as_ref()?;
        let (c, pack) = (o.client.as_ref()?, o.pack.as_ref()?);
        let kit = &c.sheet.kit;
        let manifest = self.content.manifest.as_ref();
        let in_hand = kit
            .primary
            .and_then(|i| kit.abilities.get(i as usize))
            .and_then(|a| pack.abilities.get(a.id.0.saturating_sub(1) as usize))
            .map(|def| crate::words::ability_name(&def.key, &def.ability.name))
            .unwrap_or_default();
        // The signature goes behind the skills the kit has.
        let taken = kit.actives.iter().flatten().count() as u8;
        let name = o
            .names
            .get(&c.my_id)
            .map(|n| n.0.as_str())
            .filter(|n| !n.is_empty())
            .unwrap_or(self.opts.name.as_str());
        let around = rite::Around {
            pack,
            name,
            portrait: manifest
                .and_then(|m| portrait_key(m, Some(pack), &card.build))
                .map(str::to_string),
            in_hand,
            key: Some(keys::Action::Skill(taken + 1)),
        };
        let icon = |key: &str| manifest.and_then(|m| m.ability(key)?.icon.clone());
        Some(rite::Facts::of(card, &around, icon))
    }

    /// `FromZone::Bound`: the rite is done. The banner waits for the word of the cell when an
    /// Essence woke, which is said next.
    pub(in crate::app) fn on_bound(&mut self, form: Option<u16>) {
        let late = self.journey().is_some_and(|j| j.bound);
        if let Some((card, _)) = self.screens.cards.rite() {
            self.screens.notices.answer(card);
            self.screens.cards.forget(card);
        }
        if form.is_none() {
            self.screens.moments.bound = None;
            let title = w(W::RiteDoneTitle);
            self.screens
                .notices
                .unlock("rite", Banner::news(title, w(W::RiteDoneWithout)));
            return;
        }
        let weapon = self.screens.moments.bound.take().map(|(_, weapon)| weapon);
        self.screens.moments.bound = Some((form, weapon.unwrap_or_default()));
        self.screens.moments.late = late;
    }

    /// The rite opened the signature's cell: the banner of it, with where it lives when the
    /// weapon in hand is another. (The arena's word needs none of its own: it is on it.)
    pub(super) fn rite_unlocked(&mut self, cell: u8, ability: Option<u16>) {
        if cell != opens::SIGNATURE {
            return;
        }
        // (No rite was performed: the Warden's fall woke it, as it does until the rite is an
        // act. The banner says the skill and nothing of being bound.)
        let performed = self.screens.moments.bound.take();
        let bound = performed.is_some();
        let (form, weapon) = performed.unwrap_or_default();
        let manifest = self.content.manifest.as_ref();
        let icon = |key: &str| manifest.and_then(|m| m.ability(key)?.icon.clone());
        let Some(o) = &self.online else { return };
        let (Some(c), Some(pack)) = (&o.client, &o.pack) else {
            return;
        };
        let facts = unlock::Facts::of(cell, ability.or(form), pack, &c.sheet.kit, icon);
        let Some(mut facts) = facts else { return };
        let late = !bound || self.screens.moments.late;
        facts.over = w(if late {
            W::RiteDoneLate
        } else {
            W::RiteDoneOver
        })
        .to_string();
        let mut done = String::new();
        if ability.is_none() && bound {
            facts.action = None;
            done = say(W::RiteDoneElsewhere, &[("item", weapon.as_str().into())]);
        }
        let next = if late { "" } else { w(W::RiteDoneArena) };
        let banner = facts.banner(done, next.to_string());
        self.screens.notices.unlock("rite", banner);
    }
}
