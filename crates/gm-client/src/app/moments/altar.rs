//! The rite's moments (START.md 3.2): the altar's key, the hub's card, the asking, and the
//! banner once it is done. The rite itself is a scene the zone plays (docs/SCENES.md, the
//! row `rite`; `scene.rs`): its word comes before `Bound`, and the banner and the lit cell
//! wait for its gift.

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

    /// The altar would refuse the rite for a stage before it (START.md 3.2): not bound, and
    /// the Rite cannot be begun yet. A person who speaks beside it comes first (TB-294).
    pub(in crate::app) fn rite_early(&self) -> bool {
        let pack = self.online.as_ref().and_then(|o| o.pack.as_ref());
        !self.journey().is_some_and(|j| j.bound)
            && !pack.is_some_and(|p| rite_open(p, self.passed()))
    }

    /// `E` at an altar: the hub's card is asked for.
    pub(in crate::app) fn ask_altar(&mut self) {
        if let Some(o) = &mut self.online {
            o.net.send_control(FromClient::Altar);
        }
        self.screens.lessons.asked();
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
                match self.screens.cards.rite() {
                    Some((_, facts)) => facts.refuse(why),
                    None => self.toast_here("rite", Tone::Bad, why),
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
            self.toast_here("rite", Tone::Bad, line);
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

    /// Why the rite cannot be performed yet: the first stage before it not passed. One
    /// that this raid can no longer give (its room is down and it is not his) is said so:
    /// "The Warden still lives" sent a player to a Warden who lay dead (2026-12-26).
    fn rite_missing(&self) -> String {
        let online = self.online.as_ref();
        let pack = online.and_then(|o| o.pack.as_ref());
        let stage = pack.and_then(|pack| pack.current_stage(self.passed()));
        let gone = online
            .zip(pack)
            .zip(stage)
            .and_then(|((o, pack), (_, s))| o.stage_gone(pack, s));
        let key = stage.map_or(gm_net::control::WARDEN, |(_, s)| s.key.as_str());
        match gone {
            Some(gone) => gm_words::order::rite_gone(key, gone),
            None => gm_words::order::rite_waits(key),
        }
    }

    /// `FromZone::RiteLate`: the hub is slow and may have performed the rite. The card goes
    /// (its "Not yet" would promise what nobody can keep now), a line says that the word is
    /// still to come, and `Bound` raises its banner as ever.
    pub(in crate::app) fn on_rite_late(&mut self) {
        if let Some((card, _)) = self.screens.cards.rite() {
            self.screens.notices.answer(card);
            self.screens.cards.forget(card);
        }
        self.toast("rite", Tone::Plain, w(W::SaidRiteLateText));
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
            rate: c.rate,
            name,
            portrait: face_of(o, manifest, c.my_id),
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
        // (The zone shows the rite as a scene, called before this word: what there is to
        // read of it comes after the scene.)
        if form.is_none() {
            self.screens.moments.bound = None;
            let title = w(W::RiteDoneTitle);
            self.after_the_scene(Banner::news(title, w(W::RiteDoneWithout)), None);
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
        // (Nothing here: the word of a rite whose answer was lost, read by the zone since. The
        // weapon it woke in is not known then.)
        let (form, weapon) = self.screens.moments.bound.take().unwrap_or_default();
        let manifest = self.content.manifest.as_ref();
        let icon = |key: &str| manifest.and_then(|m| m.ability(key)?.icon.clone());
        let Some(o) = &self.online else { return };
        let (Some(c), Some(pack)) = (&o.client, &o.pack) else {
            return;
        };
        let facts = unlock::Facts::of(cell, ability.or(form), pack, &c.sheet.kit, icon);
        let Some(mut facts) = facts else { return };
        let late = self.screens.moments.late;
        facts.over = w(if late {
            W::RiteDoneLate
        } else {
            W::RiteDoneOver
        })
        .to_string();
        let mut done = String::new();
        if ability.is_none() && !weapon.is_empty() {
            facts.action = None;
            done = say(W::RiteDoneElsewhere, &[("item", weapon.as_str().into())]);
        }
        let next = if late { "" } else { w(W::RiteDoneArena) };
        let banner = facts.banner(done, next.to_string());
        self.after_the_scene(banner, Some(cell));
    }
}

/// Whether the Rite can be begun by one who has passed `passed`: every stage of the
/// journey's own before it is passed. The hub's rule (`rite::first_missing`), by which it
/// answers "Finish ... first" otherwise.
fn rite_open(pack: &ContentPack, passed: &[String]) -> bool {
    let before = pack.stages.iter().take_while(|s| s.trial != RITE);
    before
        .filter(|s| s.part.is_empty())
        .all(|s| passed.contains(&s.trial))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// START.md 3.2 (TB-294): the Rite can be begun once the six stages before it are
    /// passed, and not before; a stage of another part is not asked for.
    #[test]
    fn the_rite_is_open_once_the_stages_before_it_are_passed() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
        let rate = gm_core::tick::TickRate::COMBAT;
        let mut pack = gm_content::load_dir(std::path::Path::new(dir), rate).expect("the content");
        let upto = |n: usize, pack: &ContentPack| -> Vec<String> {
            pack.stages
                .iter()
                .take(n)
                .map(|s| s.trial.clone())
                .collect()
        };
        let rite = pack.stages.iter().position(|s| s.trial == RITE);
        let rite = rite.expect("a stage of the rite");
        assert!(!rite_open(&pack, &[]), "a newcomer");
        assert!(
            !rite_open(&pack, &upto(rite - 1, &pack)),
            "the Warden stands"
        );
        assert!(rite_open(&pack, &upto(rite, &pack)));
        pack.stages[1].part = "valley".into();
        let mut passed = upto(rite, &pack);
        passed.remove(1);
        assert!(rite_open(&pack, &passed), "a stage of another part");
    }
}
