//! The own death's moments (START.md 5): the blows as they fall, what killed one, and the
//! card's facts of both.

use super::*;

impl App {
    fn who_struck(&self, id: u32) -> Option<Who> {
        let here = self.who(id);
        here.or_else(|| self.screens.moments.blows.who(id))
    }

    /// Who a body is, in words.
    fn who(&self, id: u32) -> Option<Who> {
        let o = self.online.as_ref()?;
        if let Some(BodyKind::Creature { def }) = o.kinds.get(&id) {
            let def = o.pack.as_ref()?.creatures.get(*def as usize)?;
            return Some(Who::creature(&def.key, &def.name));
        }
        o.names.get(&id).map(|n| Who::person(&n.0))
    }

    fn kit_of(&self, id: u32) -> Vec<gm_core::vocab::Ability> {
        let kit = || {
            let o = self.online.as_ref()?;
            let pack = o.pack.as_ref()?;
            let BodyKind::Creature { def } = o.kinds.get(&id)? else {
                return None;
            };
            let build = &pack.creatures.get(*def as usize)?.build;
            Some(gm_core::build::Kit::from_build(build, &Default::default(), pack).abilities)
        };
        kit().unwrap_or_default()
    }

    /// `FromZone::Hit`, as it comes and not as it is drawn: the death may be the next word. The
    /// own hand struck, or the own body was: a fight goes on, and the death card keeps the
    /// blows on the own body.
    pub(in crate::app) fn blow_told(&mut self, attacker: u32, target: u32, amount: u16) {
        let me = self
            .online
            .as_ref()
            .and_then(|o| Some(o.client.as_ref()?.my_id));
        if me == Some(target) || me == Some(attacker) {
            self.screens.moments.struck = self.game_seconds();
        }
        if me == Some(target) {
            self.took_blow(attacker, amount);
        }
    }

    /// A blow landed on the own body: kept for the death card.
    fn took_blow(&mut self, attacker: u32, amount: u16) {
        let now = self.game_seconds();
        let who = self.who(attacker);
        let Some(c) = self.online.as_ref().and_then(|o| o.client.as_ref()) else {
            return;
        };
        let effects: Vec<(Status, u32, u32)> = c
            .mover
            .statuses
            .active()
            .filter_map(|slot| {
                let status = slot
                    .status
                    .filter(|s| matches!(s, Status::Bleed | Status::Burn | Status::Venom))?;
                let layers = match status {
                    Status::Venom => slot.stacks.max(1) as f32,
                    _ => 1.0,
                };
                Some((status, slot.source, (slot.magnitude * layers).ceil() as u32))
            })
            .collect();
        let blows = &mut self.screens.moments.blows;
        blows.struck_by(attacker, who);
        blows.told(attacker, c, now);
        blows.took(attacker, amount as u32, &effects, now);
    }

    /// `FromZone::Encounter`: a fight that is on holds its dead (COMPANIONS.md 9).
    pub(in crate::app) fn fight_told(&mut self, name: &str, state: EncounterState) {
        let now = self.game_seconds();
        let m = &mut self.screens.moments;
        match state {
            EncounterState::Engaged => {
                if !m.fights.iter().any(|f| f == name) {
                    m.fights.push(name.to_string());
                }
            }
            _ => {
                let own = m.fights.iter().any(|f| f == name);
                m.fights.retain(|f| f != name);
                m.fight_over = now;
                // (The zone says the sentence; the tracker keeps the short of it.)
                if let Some(o) = self.online.as_mut()
                    && own
                    && state == EncounterState::Reset
                    && o.is_of_the_stage(name)
                {
                    o.hud.order.again = Some(Instant::now());
                }
            }
        }
    }

    /// `FromZone::Death`: how the own body died. A card where the journey is walked; in a
    /// zone it has no stage in (the arena), where one is back in the fight in three seconds,
    /// one line.
    pub(in crate::app) fn on_death(&mut self, d: Death) {
        let now = self.game_seconds();
        // One death at a time: the last one's card, if it was left up, is old news.
        let before = self.screens.moments.fallen.take();
        if let Some(card) = before.and_then(|before| before.card) {
            self.screens.notices.answer(card);
            self.screens.cards.forget(card);
        }
        let Some(o) = &self.online else { return };
        let killer = self.who_struck(d.killer);
        let secs = death::whole(RESPAWN_MS as f32 / 1000.0);
        let stages = o.pack.as_ref().map_or(&[][..], |pack| &pack.stages);
        if !death::is_a_card(stages, &o.zone_name) {
            let who = match &killer {
                Some(who) => gm_words::capital(&who.a),
                None => w(W::DeathNobody).to_string(),
            };
            let args = [("who", who.as_str().into()), ("secs", secs.as_str().into())];
            let line = say(W::DeathArena, &args);
            self.screens.moments.fell(None, now);
            self.toast_here(DEATH_LINE, Tone::Bad, line);
            return;
        }
        let facts = self.death_facts(&d, killer);
        let card = self
            .screens
            .notices
            .card("death", CARD_DEATH, facts.said.clone());
        self.screens
            .cards
            .hold(card, cards::Body::Death(Box::new(facts)));
        self.screens.moments.fell(Some(card), now);
    }

    fn death_facts(&self, d: &Death, killer: Option<Who>) -> death::Facts {
        let over_time = d.by == Delivery::Dot;
        // What takes health over time says what it is by its kind of damage.
        let effect = match d.dtype {
            DamageType::Fire => Status::Burn,
            DamageType::Grass => Status::Venom,
            _ => Status::Bleed,
        };
        let effect_name = find("status", effect.name(), "name").unwrap_or_default();
        // The ability of the killing blow: of those its body was at, the one that deals what
        // the zone says it was; where none does, none is named.
        let pack = self.online.as_ref().and_then(|o| o.pack.as_ref());
        let fits = |i: &&u16| {
            let def = pack.and_then(|p| p.abilities.get(**i as usize));
            def.is_some_and(|def| death::can_be(&def.ability, d.by, d.dtype))
        };
        let mut rows = Vec::new();
        let mut with = None;
        let mut seen = None;
        for (i, blow) in self.screens.moments.blows.last().enumerate() {
            let last = i == 0 && blow.from == d.killer;
            let by = match blow.by {
                _ if last && over_time => death::By::Effect(effect),
                _ if last => blow
                    .acts
                    .iter()
                    .find(fits)
                    .map_or(death::By::Unseen, |i| death::By::Ability(*i)),
                by => by,
            };
            if let (true, death::By::Ability(i)) = (last, by) {
                seen = pack.and_then(|p| p.abilities.get(i as usize));
            }
            let row = self.death_row(blow, by, last.then_some(d.dtype));
            if last && !over_time && !row.what.is_empty() {
                with = Some(row.what.clone());
            }
            rows.push(row);
        }
        if over_time {
            with = Some(effect_name.to_string());
        }
        let platform = if self.pointer.fingers.seen {
            Platform::Touch
        } else {
            self.input.platform()
        };
        let kit = self.kit_of(d.killer);
        let of = death::blows_of(seen.map(|def| &def.ability), &kit, d.by, d.dtype);
        let last = death::Last {
            effect: over_time.then_some(effect),
            of: &of,
        };
        // Who fell with nothing but the rite before him need not come back here for it.
        let zone = (self.online.as_ref()).map(|o| o.zone_name.clone());
        let zone = zone.unwrap_or_default();
        let at_the_rite = pack.is_some_and(|pack| death::at_the_rite(pack, &zone, self.passed()));
        let town = at_the_rite.then(|| w(W::AdviceTownAltar).to_string());
        let cleanse = self.own_cleanse();
        let client = self.online.as_ref().and_then(|o| o.client.as_ref());
        let cells = self.online.as_ref().map(shown_cells).unwrap_or_default();
        let own = death::Own {
            cleanse: cleanse.as_deref(),
            guard: client.and_then(|c| c.sheet.kit.guard_verb()),
            kit: crate::app::lessons::kit_cell(&cells).map(|cell| cell.action),
            style: self.style(),
            platform,
        };
        death::Facts {
            said: death::sentence_of(killer.as_ref(), with.as_deref(), over_time),
            rows,
            tries: town
                .into_iter()
                .chain(death::tries(d.advice, last, killer.as_ref(), own))
                .take(death::TRIES)
                .collect(),
            zone,
            rise: Rise::In(RESPAWN_MS as f32 / 1000.0),
            unbound: self.owner().is_some() && self.journey().is_some_and(|j| !j.bound),
            bandages: d.bandages,
        }
    }

    /// A row of "What hit you".
    fn death_row(
        &self,
        blow: &cards::Blow,
        by: death::By,
        dtype: Option<DamageType>,
    ) -> death::Row {
        let manifest = self.content.manifest.as_ref();
        let def = match by {
            death::By::Ability(index) => self
                .online
                .as_ref()
                .and_then(|o| o.pack.as_ref()?.abilities.get(index as usize)),
            _ => None,
        };
        let (what, icon) = match (by, def) {
            (_, Some(def)) => (
                crate::words::ability_name(&def.key, &def.ability.name),
                manifest.and_then(|m| m.ability(&def.key)?.icon.clone()),
            ),
            (death::By::Effect(status), _) => (
                find("status", status.name(), "name")
                    .unwrap_or_default()
                    .to_string(),
                manifest.and_then(|m| m.status_icon(status.name()).map(str::to_string)),
            ),
            _ => (String::new(), None),
        };
        let kind = dtype.or_else(|| def.and_then(crate::describe::damage_kind));
        let over_time = matches!(by, death::By::Effect(_));
        death::Row {
            who: self
                .who_struck(blow.from)
                .map_or_else(|| w(W::DeathNobody).to_string(), |who| who.name),
            what,
            icon,
            amount: death::amount(blow.amount, kind, over_time),
            last: dtype.is_some(),
        }
    }

    /// The own skill that washes harmful effects off oneself, by name.
    fn own_cleanse(&self) -> Option<String> {
        use gm_core::vocab::Verb;
        let o = self.online.as_ref()?;
        let (kit, pack) = (&o.client.as_ref()?.sheet.kit, o.pack.as_ref()?);
        let index = kit.actives.iter().flatten().find_map(|slot| {
            let ability = kit.abilities.get(*slot as usize)?;
            let washes = ability.steps.iter().any(|step| match &step.verb {
                Verb::ApplyStatus(st) => st.status == Status::Cleanse,
                Verb::AreaEffect(area) => {
                    area.effects.iter().any(|st| st.status == Status::Cleanse)
                }
                _ => false,
            });
            washes.then_some(ability.id.0.saturating_sub(1) as usize)
        })?;
        let def = pack.abilities.get(index)?;
        Some(crate::words::ability_name(&def.key, &def.ability.name))
    }
}
