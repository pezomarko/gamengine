//! What the game says at its moments (CLIENT.md 4.8): the zone's words about a stage, an
//! unlock and the own death made into the facts of a card or a banner (`crate::cards`), and
//! the cards' answers. Nothing here decides a rule: what counted, what was paid and what was
//! opened is as the zone says it.

use super::*;
use crate::cards::{self, Blows, CardAction, Rise, Who, death, pay, result, rite, unlock};
use crate::notice::{Banner, CARD_DEATH, CARD_RESULT, CARD_RITE, Card, Tone};
use gm_core::build::opens;
use gm_core::sim::RESPAWN_MS;
use gm_core::vocab::{DamageType, Status};
use gm_net::control::{ARRIVAL, Death, Delivery, Journey, RITE, RiteCard, TrialResult};
use gm_words::{W, find, say, w};

/// How long a pass that opens a cell waits for the word of what sits in it, before the card
/// says the pass alone. (The two come in one breath of the zone's.)
const UNLOCK_WAIT_SECS: f32 = 2.0;
/// A result is read out of a fight: its card, which takes the pointer and the keys, waits
/// until no fight one is in goes on and nothing was struck either way for this long.
const CALM_SECS: f32 = 2.5;
/// After a death the own body is still standing in the snapshots that are on their way: it
/// counts as up again once it was seen down, or this long after.
const DOWN_SEEN_SECS: f32 = 1.5;
/// How long what a fight gave is kept for the card of its stage: it is told as the fight
/// ends, the verdict once the hub has the pass.
const DROPPED_SECS: f32 = 30.0;

/// The cells of the bar a stage's pass opens (the rite's is the rite's own to tell).
const CELLS: u8 = opens::SECOND | opens::SPELL;

/// The own death, until the body stands again.
struct Fallen {
    card: Card,
    at: f32,
    seen_down: bool,
}

/// What the moments keep of a zone between messages.
#[derive(Default)]
pub(super) struct Moments {
    /// The last blows on the own body.
    blows: Blows,
    /// A pass fought alone whose cell is told of next: its banner says both.
    waits: Option<(result::Facts, f32)>,
    /// What the last fight gave (its encounter, in words, when).
    dropped: Option<(String, String, f32)>,
    /// Results that came while another fight went on: their cards come when it is over.
    results: Vec<result::Facts>,
    /// When the own body last struck or was struck.
    struck: f32,
    /// The rite was performed: the form its Essence took and the weapon it woke in, until
    /// the word of the signature's cell comes and the banner is made of both.
    bound: Option<(Option<u16>, String)>,
    /// It was the one late waking: the build had been bound before.
    late: bool,
    /// The own death whose body is not up yet.
    fallen: Option<Fallen>,
    /// The encounters the own body is in, and when the last one ended: one that is on holds
    /// its dead.
    fights: Vec<String>,
    fight_over: f32,
}

impl App {
    /// Seconds since the client started: the lanes' own clock.
    fn seconds(&self) -> f32 {
        self.clock.started.elapsed().as_secs_f32()
    }

    /// A card has the slot and is drawn: it has the pointer and the keys.
    pub(super) fn card_up(&self) -> bool {
        self.screens.notices.card_up().is_some() && !self.screens.chat.open && self.in_zone()
    }

    /// The name of the card that is up, as a screen's.
    pub(super) fn card_name(&self) -> Option<&'static str> {
        let card = self.screens.notices.card_up().filter(|_| self.card_up())?;
        self.screens.cards.name(card)
    }

    /// The zone was left: its cards go, and what was kept for them.
    pub(super) fn clear_moments(&mut self) {
        for card in self.screens.cards.all() {
            self.screens.notices.answer(card);
        }
        self.screens.cards.clear();
        self.screens.moments = Moments::default();
    }

    /// What a card asked for.
    pub(super) fn card_act(&mut self, card: Card, action: CardAction) {
        let open = match action {
            CardAction::None => return,
            // The card waits for the answer.
            CardAction::Bind(item) => {
                self.bind(item);
                return;
            }
            CardAction::Done => None,
            CardAction::Open(action) => keys::screen_key(action),
        };
        // The cell a stage opened was lit as the word came, behind the card that told of it:
        // it is lit for its seconds from here on, when it can be seen.
        if let Some(cell) = self.screens.cards.opened(card) {
            self.hud_unlocked(cell);
        }
        self.screens.notices.answer(card);
        self.screens.cards.forget(card);
        // (With another card behind it the window waits to be asked for again.)
        if let Some(key) = open.filter(|_| !self.capturing()) {
            self.ui_key(key);
        }
    }

    // ---------- the journey ----------

    /// Where the character stands on its journey, as the zone last said.
    fn journey(&self) -> Option<&Journey> {
        self.online.as_ref()?.hud.journey.as_ref()
    }

    /// The trials the character has passed.
    fn passed(&self) -> &[String] {
        self.journey().map_or(&[], |j| j.passed.as_slice())
    }

    /// `FromZone::Journey`, before the HUD takes it: the first stage passes with the first
    /// blow landed, which is no fight and has no verdict (START.md 5). It is said here, in a
    /// line; the tracker has the next one.
    pub(super) fn on_journey_step(&mut self, now: &Journey) {
        let has = |j: &Journey| j.passed.iter().any(|t| t == ARRIVAL);
        // (A new character's journey is not told before it changes: what tells its first
        // blow from a login of one long arrived is the blow.)
        let struck = self.online.as_ref().is_some_and(|o| o.hud.struck);
        if struck && has(now) && !self.journey().is_some_and(has) {
            let said = |field| find("stage", ARRIVAL, field).unwrap_or_default();
            let banner = Banner::news(said("done"), said("said"));
            self.screens.notices.banner("result.arrival", banner);
        }
    }

    /// `FromZone::Loot`: what a fight gave, in words, for the card of its stage.
    pub(super) fn fight_gave(&mut self, encounter: &str, list: &str) {
        let now = self.seconds();
        self.screens.moments.dropped = Some((encounter.to_string(), list.to_string(), now));
    }

    /// `FromZone::TrialResult`: a stage passed or not, for the first time, is a card; one
    /// passed again is a line. A stage passed alone that opens a cell has nothing to tell of
    /// who did what: it is said by the unlock's banner.
    pub(super) fn on_trial_result(&mut self, r: TrialResult) {
        let Some(pack) = self.online.as_ref().and_then(|o| o.pack.as_ref()) else {
            return;
        };
        let Some((_, stage)) = pack.stage_of(&r.key) else {
            self.on_role_trial(&r);
            return;
        };
        let known = self.passed().contains(&r.key);
        if r.passed && !r.first {
            let name = find("stage", &stage.key, "name").unwrap_or(&stage.name);
            let line = say(W::StagecardAgainDone, &[("stage", name.into())]);
            let id = format!("result.{}", stage.key);
            let why = pay::Pay::of(&r, stage, None, None).sentences().join(" ");
            self.screens.notices.toast_from(&id, Tone::Good, line, why);
            return;
        }
        if !r.passed && known {
            return;
        }
        let alone = r.passed && r.helpers.is_empty() && stage.opens & CELLS != 0;
        let Some(facts) = self.result_facts(&r) else {
            return;
        };
        if alone {
            let until = self.seconds() + UNLOCK_WAIT_SECS;
            self.screens.moments.waits = Some((facts, until));
            return;
        }
        self.result_card(facts);
    }

    /// A role's trial against the Warden (COMPANIONS.md 11): for the bound, and one line. A
    /// newcomer who has just felled him is not told of four tests nobody spoke of.
    fn on_role_trial(&mut self, r: &TrialResult) {
        if !self.journey().is_some_and(|j| j.bound) {
            return;
        }
        let name = find("trial", &r.key, "name").unwrap_or_default();
        let trial = [("trial", name.into())];
        let id = format!("trial.{}", r.key);
        let (tone, line) = if r.passed {
            (Tone::Good, say(W::TrialcardPassed, &trial))
        } else {
            (Tone::Plain, say(W::TrialcardFailed, &trial))
        };
        let why = r.failure.map(result::why_not).unwrap_or_default();
        self.screens.notices.toast_from(&id, tone, line, why);
    }

    /// What the card of a stage's verdict says.
    fn result_facts(&self, r: &TrialResult) -> Option<result::Facts> {
        let o = self.online.as_ref()?;
        let pack = o.pack.as_ref()?;
        let trial = pack.trials.iter().find(|t| t.key == r.key);
        let now = self.seconds();
        let dropped = self.screens.moments.dropped.as_ref();
        let dropped = dropped.filter(|(encounter, _, at)| {
            now - at < DROPPED_SECS && trial.is_some_and(|t| &t.encounter == encounter)
        });
        let looks = crate::bag::ItemLooks {
            manifest: self.content.manifest.as_ref(),
        };
        let around = result::Around {
            pack,
            passed: self.passed(),
            here: &o.zone_name,
            again: self.back_in(&r.key).filter(|_| !r.passed),
            dropped: dropped.map(|(_, list, _)| list.as_str()),
            kit: looks.icon_of(pay::KIT),
            held: o
                .bar
                .iter()
                .position(|cell| cell.as_deref() == Some(pay::KIT))
                .and_then(|cell| Some(*o.client.as_ref()?.mover.bar.get(cell)?)),
        };
        result::Facts::of(r, &around)
    }

    /// The card of a stage's verdict, now or when it is calm.
    fn result_card(&mut self, facts: result::Facts) {
        if self.calm() {
            self.raise_result(facts);
            return;
        }
        // The squad has gone on into the next fight: the news in a line now (an unlock's
        // banner says it with the skill), the card when there is time to read it.
        let told = facts.passed && self.opens(&facts.trial) & CELLS != 0;
        if !told {
            let line = match facts.passed {
                true => facts.pay.sentences().join(" "),
                false => facts.why.clone(),
            };
            self.screens.notices.banner(
                &format!("result.{}", facts.stage),
                Banner::news(facts.title.clone(), line),
            );
        }
        self.screens.moments.results.push(facts);
    }

    /// What the stage of a trial opens (bits of `opens`).
    fn opens(&self, trial: &str) -> u8 {
        let pack = self.online.as_ref().and_then(|o| o.pack.as_ref());
        pack.and_then(|pack| pack.stage_of(trial))
            .map_or(0, |(_, stage)| stage.opens)
    }

    /// Nothing is being fought: a card may take the pointer and the keys.
    fn calm(&self) -> bool {
        let m = &self.screens.moments;
        let alive = self
            .online
            .as_ref()
            .and_then(|o| o.client.as_ref())
            .is_some_and(|c| c.own_alive);
        alive && m.fights.is_empty() && self.seconds() - m.struck > CALM_SECS
    }

    fn raise_result(&mut self, facts: result::Facts) {
        let pay = facts.pay.sentences().join(" ");
        let mut said = vec![facts.title.as_str(), &pay, &facts.why];
        said.retain(|line| !line.is_empty());
        let said = said.join(w(W::RulesJoin));
        let id = format!("result.{}", facts.stage);
        let card = self.screens.notices.card(&id, CARD_RESULT, said);
        self.screens
            .cards
            .hold(card, cards::Body::Result(Box::new(facts)));
    }

    /// How long until the creatures of a trial's fight stand up again, in seconds: the
    /// slowest of those the map posts for it.
    fn back_in(&self, trial: &str) -> Option<u32> {
        let pack = self.online.as_ref()?.pack.as_ref()?;
        let encounter = &pack.trials.iter().find(|t| t.key == trial)?.encounter;
        self.bsp
            .creature_posts()
            .iter()
            // (`yard#2` is a post of `yard`.)
            .filter(|p| p.encounter.split('#').next() == Some(encounter.as_str()))
            .filter_map(|p| pack.creature(&p.creature))
            .map(|(_, def)| def.respawn_s as u32)
            .max()
            .filter(|secs| *secs > 0)
    }

    /// `FromZone::Trial`, right after the verdict: its sentence is the log's, but for a
    /// first pass whose coin went elsewhere (a stage pays an account once): there it is the
    /// zone's word on that, and stands where the pay would.
    pub(super) fn on_trial(&mut self, key: &str, name: &str, passed: bool, detail: &str) {
        log::info!("trial {name}: passed {passed}: {detail}");
        let m = &mut self.screens.moments;
        let waiting = m.waits.iter_mut().map(|(facts, _)| facts);
        let told = waiting
            .chain(&mut m.results)
            .chain(self.screens.cards.results())
            .find(|facts| facts.trial == key && facts.pay.owed);
        if let Some(facts) = told.filter(|_| passed) {
            facts.pay.told(detail);
        }
    }

    /// `FromZone::Unlocked`: a pass opened a cell of the kit. On the stage's own card while
    /// that is there, else a banner of its own.
    pub(super) fn on_unlocked(&mut self, stage: &str, cell: u8, ability: Option<u16>) {
        if stage == RITE {
            self.rite_unlocked(cell, ability);
            return;
        }
        let manifest = self.content.manifest.as_ref();
        let icon = |key: &str| manifest.and_then(|m| m.ability(key)?.icon.clone());
        let Some(o) = &self.online else { return };
        let (Some(c), Some(pack)) = (&o.client, &o.pack) else {
            return;
        };
        let Some(facts) = unlock::Facts::of(cell, ability, pack, &c.sheet.kit, icon) else {
            return;
        };
        log::info!("unlocked at {stage}: {}", facts.name);
        let m = &mut self.screens.moments;
        if let Some(card) = self
            .screens
            .cards
            .results()
            .find(|card| card.stage == stage && card.unlock.is_none())
        {
            card.unlock = Some(facts);
            return;
        }
        // Its card waits for a fight to end: the skill is good for that fight, so the banner
        // tells of it now, and the card again among the rest.
        let later = m.results.iter_mut().find(|card| card.stage == stage);
        let mut paid = Vec::new();
        if let Some(card) = later {
            card.unlock = Some(facts.clone());
            paid = card.pay.sentences();
        }
        // The pass it came with, if that waited for this word.
        let waited = m.waits.take_if(|(pass, _)| pass.stage == stage);
        let trial = pack
            .stages
            .iter()
            .find(|s| s.key == stage)
            .map_or("", |s| s.trial.as_str());
        let sentence = |text: &str| say(W::StagecardGetsText, &[("text", text.into())]);
        let mut done = vec![sentence(find("stage", stage, "done").unwrap_or_default())];
        done.extend(waited.iter().flat_map(|(pass, _)| pass.pay.sentences()));
        done.extend(paid);
        let next = result::next_stage(pack, self.passed(), trial, &o.zone_name)
            .map(|(name, _)| say(W::StagecardNext, &[("stage", name.as_str().into())]))
            .unwrap_or_default();
        let banner = facts.banner(done.join(" "), next);
        self.screens
            .notices
            .unlock(&format!("unlock.{stage}.{cell}"), banner);
    }

    // ---------- the rite ----------

    /// What `E` does at an altar within reach: the rite, or for one bound without an Essence
    /// its waking; nothing for one who has done both.
    pub(super) fn altar_does(&self) -> Option<W> {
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
    pub(super) fn ask_altar(&mut self) {
        if let Some(o) = &mut self.online {
            o.net.send_control(FromClient::Altar);
        }
    }

    /// The card's gold button: the rite is performed, or refused (`FromZone::Rite`).
    fn bind(&mut self, item: Option<i64>) {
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
    pub(super) fn on_rite(&mut self, answer: Result<RiteCard, String>) {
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
    pub(super) fn on_bound(&mut self, form: Option<u16>) {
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
    fn rite_unlocked(&mut self, cell: u8, ability: Option<u16>) {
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

    // ---------- the own death ----------

    /// Who a body is, in words.
    fn who(&self, id: u32) -> Option<Who> {
        let o = self.online.as_ref()?;
        if let Some(BodyKind::Creature { def }) = o.kinds.get(&id) {
            let def = o.pack.as_ref()?.creatures.get(*def as usize)?;
            return Some(Who::creature(&def.key, &def.name));
        }
        o.names.get(&id).map(|n| Who::person(&n.0))
    }

    /// The own hand struck, or the own body was: a fight goes on.
    pub(super) fn blows_fall(&mut self) {
        self.screens.moments.struck = self.seconds();
    }

    /// A blow landed on the own body (`FromZone::Hit`): kept for the death card.
    pub(super) fn took_blow(&mut self, attacker: u32, amount: u16) {
        self.blows_fall();
        let now = self.seconds();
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
                    .filter(|s| matches!(s, Status::Bleed | Status::Burn))?;
                Some((status, slot.source, slot.magnitude.ceil() as u32))
            })
            .collect();
        self.screens
            .moments
            .blows
            .took(attacker, amount as u32, &effects, now);
    }

    /// `FromZone::Encounter`: a fight that is on holds its dead (COMPANIONS.md 9).
    pub(super) fn fight_told(&mut self, name: &str, state: EncounterState) {
        let now = self.seconds();
        let m = &mut self.screens.moments;
        match state {
            EncounterState::Engaged => {
                if !m.fights.iter().any(|f| f == name) {
                    m.fights.push(name.to_string());
                }
            }
            _ => {
                m.fights.retain(|f| f != name);
                m.fight_over = now;
            }
        }
    }

    /// `FromZone::Death`: how the own body died. A card where the journey is walked; in a
    /// zone it has no stage in (the arena), where one is back in the fight in three seconds,
    /// one line.
    pub(super) fn on_death(&mut self, d: Death) {
        let Some(o) = &self.online else { return };
        let killer = self.who(d.killer);
        let secs = death::whole(RESPAWN_MS as f32 / 1000.0);
        let stages = o.pack.as_ref().map_or(&[][..], |pack| &pack.stages);
        if !death::is_a_card(stages, &o.zone_name) {
            let who = match &killer {
                Some(who) => crate::goods::sentence_start(&who.a),
                None => w(W::DeathNobody).to_string(),
            };
            let args = [("who", who.as_str().into()), ("secs", secs.as_str().into())];
            self.toast("death", Tone::Bad, say(W::DeathArena, &args));
            return;
        }
        let facts = self.death_facts(&d, killer);
        let now = self.seconds();
        // One death at a time: the last one's card, if it was left up, is old news.
        if let Some(before) = self.screens.moments.fallen.take() {
            self.screens.notices.answer(before.card);
            self.screens.cards.forget(before.card);
        }
        let card = self
            .screens
            .notices
            .card("death", CARD_DEATH, facts.said.clone());
        self.screens
            .cards
            .hold(card, cards::Body::Death(Box::new(facts)));
        self.screens.moments.fallen = Some(Fallen {
            card,
            at: now,
            seen_down: false,
        });
    }

    fn death_facts(&self, d: &Death, killer: Option<Who>) -> death::Facts {
        let over_time = d.by == Delivery::Dot;
        // What takes health over time says what it is by its kind of damage.
        let effect = match d.dtype {
            DamageType::Fire => Status::Burn,
            _ => Status::Bleed,
        };
        let effect_name = find("status", effect.name(), "name").unwrap_or_default();
        let mut rows = Vec::new();
        let mut with = None;
        for (i, blow) in self.screens.moments.blows.last().enumerate() {
            let last = i == 0 && blow.from == d.killer;
            let by = match blow.by {
                _ if last && over_time => death::By::Effect(effect),
                // A blow of a hand is no tick, whatever it took.
                death::By::Effect(_) if last => death::By::Unseen,
                by => by,
            };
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
        let named = if over_time { effect_name } else { "" };
        let cleanse = self.own_cleanse();
        death::Facts {
            said: death::sentence_of(killer.as_ref(), with.as_deref(), over_time),
            rows,
            tries: death::tries(
                d.advice,
                named,
                cleanse.as_deref(),
                killer.as_ref(),
                self.style(),
                platform,
            ),
            zone: self
                .online
                .as_ref()
                .map(|o| o.zone_name.clone())
                .unwrap_or_default(),
            rise: Rise::In(RESPAWN_MS as f32 / 1000.0),
            unbound: self.owner().is_some() && self.journey().is_some_and(|j| !j.bound),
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
                .who(blow.from)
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

    // ---------- every frame ----------

    /// Before the lanes are drawn: what everybody in sight is doing (whose blow the next one
    /// is), a pass whose unlock never came, and when the own body gets up.
    pub(super) fn moments_frame(&mut self) {
        let now = self.seconds();
        let Some(c) = self.online.as_ref().and_then(|o| o.client.as_ref()) else {
            return;
        };
        let alive = c.own_alive;
        for e in c.others_at(c.render_tick(0.0)) {
            if e.acting != 0 {
                self.screens.moments.blows.acting(e.id, e.acting - 1, now);
            }
        }
        if let Some((facts, _)) = self
            .screens
            .moments
            .waits
            .take_if(|(_, until)| now >= *until)
        {
            self.result_card(facts);
        }
        if !self.screens.moments.results.is_empty() && self.calm() {
            for facts in std::mem::take(&mut self.screens.moments.results) {
                self.raise_result(facts);
            }
        }
        let m = &mut self.screens.moments;
        let Some(fallen) = &mut m.fallen else {
            return;
        };
        fallen.seen_down |= !alive;
        let up = alive && (fallen.seen_down || now - fallen.at > DOWN_SEEN_SECS);
        let rise = if up {
            Rise::Up
        } else if !m.fights.is_empty() {
            Rise::AfterFight
        } else {
            let from = fallen.at.max(m.fight_over);
            Rise::In(RESPAWN_MS as f32 / 1000.0 - (now - from))
        };
        if let Some(facts) = self.screens.cards.death() {
            facts.rise = rise;
        }
        // A new life: its blows are its own.
        if up {
            m.blows.clear();
            m.fallen = None;
        }
    }
}
