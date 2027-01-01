//! The rite as an act (START.md 3.2): `E` at a `gm_altar` asks the hub for the rite's
//! card; the bind fixes the build, wakes the Essence in the weapon chosen and opens the
//! arena. The zone vouches for the place and the moment (a hub's character, alive, in
//! person, at an altar, out of a fight, its own and its squad's); the hub does the rest
//! in one transaction (`gm-hub/src/rite.rs`).
//!
//! **The card and the bind are tied.** The hub sends, with the card, the number of the
//! build it shows; the zone keeps it for the body and the bind carries it back, so the
//! hub binds the build that was shown or nothing. A bind no card came before is refused
//! here.
//!
//! **One thing at a time.** A card or a bind that is out holds the gate a session's
//! wearing and its change of build share, and a bind holds the character's too. Looking
//! is no act and a refused bind did nothing: neither counts against the next ask, so a
//! bind follows its card, and a new card a refusal, at once.
//!
//! **A bind is asked once and its answer is waited for**, however late: the player is
//! told once that it is late, nothing else is asked for the character meanwhile (the
//! gate it shares with a change of build), and when the answer comes the rite is done
//! or it is not, and the player is told which. What the client reads after a bind, in
//! this order: `Scene` when the rite is shown (below), `Bound { form }`, then what the
//! reading after it brings (`take_reading`): `Journey` (bound), `Worn` when the kit
//! changed (the signature, when the weapon in hand holds the Essence), `Unlocked` for the
//! signature when an Essence woke, and `Unlocked` for the arena.
//!
//! **The rite is shown as a scene** (docs/SCENES.md, the row `rite`; `rite_scene`): the
//! build is bound before its first frame, so the scene decides nothing and gives nothing.
//! Where it cannot be played (he has left the altar, somebody fights, a scene holds him)
//! nothing is shown, and his client tells the banner at once.
//!
//! Every sentence here is the words table's (`said.*`).

use super::scenes::{Anchor, SceneAsk};
use super::words::{W, because, w};
use super::*;
use crate::hub_link::BindAnswer;

/// The row of the scenes' table the rite is shown by.
const RITE_ROW: &str = "rite";

impl Run {
    /// Who may ask an altar for anything, and as whom: a hub's character, alive and in
    /// person, within reach of a `gm_altar` (the stall's rule), out of the fight lock,
    /// neither it nor its squad on an engaged encounter's ledger, and with its own things
    /// in its hands (a map may put an altar on its practice ground, and the card is of the
    /// weapon it carries). `Err`: the words for the player.
    fn at_altar(&self, id: EntityId) -> Result<CharacterId, &'static str> {
        let slot = self.hub_slots.get(&id).ok_or(w(W::SaidNotNowText))?;
        let p = self
            .zone
            .player(id)
            .filter(|p| p.alive && !p.ghost)
            // (Nor a body a scene holds: docs/SCENES.md 4.5.)
            .filter(|p| p.staged.is_none())
            .ok_or(w(W::SaidNotNowText))?;
        let feet = p.mover.mv.origin + Vec3::Z * Hull::Player.mins().z;
        if !self
            .world
            .altars
            .iter()
            .any(|&altar| stall_in_reach(altar.into(), feet.into()))
        {
            return Err(w(W::SaidRiteFarText));
        }
        let fight = self
            .zone
            .rate
            .ms_to_ticks(self.cfg.gear_after_fight.as_millis() as u32);
        if p.fought_within(self.zone.tick, fight) {
            return Err(w(W::SaidNotInFightText));
        }
        if self.director.engaged(id) {
            return Err(w(W::SaidBuildFightGoesOnText));
        }
        if slot.lent() {
            return Err(w(W::SaidPracticeWearText));
        }
        Ok(slot.character)
    }

    /// The same, with the hub to ask.
    fn may_ask(&self, id: EntityId) -> Result<(Arc<HubLink>, CharacterId), &'static str> {
        let link = self.cfg.hub.clone().ok_or(w(W::SaidNotNowText))?;
        Ok((link, self.at_altar(id)?))
    }

    /// `ClientEvent::Altar`: the card is asked of the hub. Looking changes nothing and
    /// may be done as often as wanted (one card at a time; a connection hands on four
    /// asks a second, `net.rs`); an answer that does not come in the zone's patience is
    /// said so and dropped.
    /// (A press on the run waits for the steps before it: `press.rs`.)
    pub(super) fn on_altar(&mut self, id: EntityId) {
        if !self.early(id, super::press::Press::Altar) {
            self.show_card(id);
        }
    }

    /// The same while a raid's clock runs (`raid.rs`): nothing is asked of the hub when
    /// everybody is being taken home, and no bind so near it that its answer might not come
    /// before.
    fn may_ask_yet(&self, id: EntityId, bind: bool) -> Result<(Arc<HubLink>, CharacterId), String> {
        match self.raid_at_the_altar(bind) {
            Some(why) => Err(why),
            None => self.may_ask(id).map_err(str::to_string),
        }
    }

    /// The press itself, where the body stands now.
    pub(super) fn show_card(&mut self, id: EntityId) {
        let asked = self.may_ask_yet(id, false);
        let Some(session) = self.sessions.get_mut(&id) else {
            return;
        };
        let (link, character) = match asked {
            Ok(ok) => ok,
            Err(why) => {
                session.send_control(FromZone::Rite(Err(why)));
                return;
            }
        };
        if self.build_asks.contains(&character) || !session.begin_gear_request() {
            session.send_control(FromZone::Rite(Err(w(W::SaidOneAtATimeText).into())));
            return;
        }
        let tx = self.event_tx.clone();
        tokio::spawn(async move {
            let result = tokio::time::timeout(HUB_PATIENCE, link.rite_view(character))
                .await
                .unwrap_or_else(|_| Err(w(W::SaidNoAnswerText).to_string()));
            let _ = tx
                .send(ClientEvent::RiteShown {
                    id,
                    character,
                    result,
                })
                .await;
        });
    }

    /// `ClientEvent::RiteShown`: the hub's card goes to the client that asked, and the
    /// number of the build it shows is kept for the body's bind. The card is the hub's
    /// word on the character, so two things the zone may have missed are caught up
    /// from it: a newer build than the body wears, and a rite whose answer never came.
    pub(super) fn on_rite_shown(
        &mut self,
        id: EntityId,
        character: CharacterId,
        result: Result<(control::RiteCard, u64), String>,
    ) {
        let Some(session) = self.sessions.get_mut(&id) else {
            return;
        };
        // Looking is no act: it does not count against the next ask (the bind follows
        // its card as fast as the player confirms).
        session.cancel_gear_request();
        let (card, seq) = match result {
            Ok(shown) => shown,
            Err(why) => {
                session.send_control(FromZone::Rite(Err(why)));
                return;
            }
        };
        let Some(slot) = self
            .hub_slots
            .get_mut(&id)
            .filter(|slot| slot.character == character)
        else {
            return;
        };
        slot.rite_card = Some(seq);
        let missed_the_rite = card.bound && !slot.journey.bound;
        let newer_build = seq > slot.build_seq;
        session.send_control(FromZone::Rite(Ok(card)));
        if newer_build {
            self.catch_up_build(id, character, seq);
        }
        if missed_the_rite {
            self.read_again(character);
        }
    }

    /// `ClientEvent::Bind`: the rite is asked of the hub, for the build of the card this
    /// body was last shown.
    pub(super) fn on_bind(&mut self, id: EntityId, item: Option<i64>) {
        let asked = self.may_ask_yet(id, true);
        let shown = self.hub_slots.get(&id).and_then(|slot| slot.rite_card);
        let Some(session) = self.sessions.get_mut(&id) else {
            return;
        };
        let refuse = |session: &Session, why: &str| {
            session.send_control(FromZone::Rite(Err(why.to_string())));
        };
        let (link, character) = match asked {
            Ok(ok) => ok,
            Err(why) => return refuse(session, &why),
        };
        let Some(seq) = shown else {
            return refuse(session, w(W::SaidRiteNoCardText));
        };
        // One ask at a time, of the session and of the character (the gates a change of
        // build holds): the bind and a change of build do not cross here either.
        if self.build_asks.contains(&character) || !session.begin_gear_request() {
            return refuse(session, w(W::SaidOneAtATimeText));
        }
        self.build_asks.insert(character);
        let tx = self.event_tx.clone();
        let patience = self.cfg.build_patience;
        tokio::spawn(async move {
            let bound = |result, tell| ClientEvent::RiteBound {
                id,
                character,
                result,
                tell,
            };
            let asked = link.bind(character, item, seq);
            tokio::pin!(asked);
            match tokio::time::timeout(patience, &mut asked).await {
                Ok(result) => {
                    let _ = tx.send(bound(result, true)).await;
                }
                Err(_) => {
                    // The player is told, once. The hub may have performed the rite or
                    // may perform it yet: what it answers in the end is what happened.
                    let _ = tx.send(ClientEvent::RiteLate { id }).await;
                    let late = asked.await;
                    let _ = tx.send(bound(late, false)).await;
                }
            }
        });
    }

    /// `ClientEvent::RiteLate`: the zone's patience with the hub is over. The player is
    /// told, and not as a refusal: the rite may be done. The gates stay shut until the
    /// answer is in (`on_rite_bound`).
    pub(super) fn on_rite_late(&mut self, id: EntityId) {
        if let Some(s) = self.sessions.get(&id) {
            s.send_control(FromZone::RiteLate);
        }
    }

    /// `ClientEvent::RiteBound`: the hub's answer to a bind, in time (`tell`) or after
    /// the player was told that it is late. Done: `Bound` goes to the client of the
    /// body the character has now, first; then the reading after the rite is taken
    /// (`Journey`, `Worn`, `Unlocked` follow from it), or asked for when the hub could
    /// not make one. Refused: in words, as the answer to the bind, or in a line of the
    /// zone when the player had been told to wait.
    pub(super) fn on_rite_bound(
        &mut self,
        id: EntityId,
        character: CharacterId,
        result: Result<BindAnswer, String>,
        tell: bool,
    ) {
        self.build_asks.remove(&character);
        if let Some(s) = self.sessions.get_mut(&id) {
            // A bind that was refused did nothing, and does not count against the next
            // ask either (the card is asked again at once).
            match &result {
                Ok(_) => {
                    s.end_gear_request();
                }
                Err(_) => s.cancel_gear_request(),
            }
        }
        match result {
            Ok(BindAnswer { form, reading }) => {
                let form = form.as_deref().and_then(|key| self.pack.find(key));
                info!(character, ?form, late = !tell, "the rite is done");
                if let Some(body) = self.body_of(character) {
                    if let Some(slot) = self.hub_slots.get_mut(&body) {
                        slot.rite_card = None;
                    }
                    // (Before `Bound`: a client that watches a scene keeps the banner
                    // for the scene's gift.)
                    self.rite_scene(body, form);
                    if let Some(s) = self.sessions.get(&body) {
                        s.send_control(FromZone::Bound { form });
                    }
                }
                match reading {
                    // (To the body the character has now, if it is the newer; kept for
                    // the one that arrives otherwise: as any reading.)
                    Some(reading) => self.on_worn(id, character, 0, Ok(reading), false),
                    None => self.read_again(character),
                }
            }
            Err(why) => {
                let Some(s) = self.sessions.get(&id) else {
                    return;
                };
                if tell {
                    s.send_control(FromZone::Rite(Err(why)));
                } else if why == w(W::SaidRiteNoAnswerText) {
                    // (Nobody knows whether it was performed: that is what is said.)
                    zone_line(s, why);
                } else {
                    zone_line(s, because(W::SaidRiteLateRefusedText, &why));
                }
            }
        }
    }

    /// The rite is shown (docs/SCENES.md 2.4, the row `rite`): the bound body kneels
    /// before the stone of the altar it stands at, whoever of its party stands near is a
    /// witness, and the Signature is named in it (`form`; without one, that he is bound).
    /// The anchor is the altar's STONE, looking to the map's point of it, on that
    /// point's floor: an altar's front is the map's, not where he happened to stand. An
    /// altar without a stone of its own has it thought beyond the point, on his line.
    /// Refused by the runner (docs/SCENES.md 3.1), or he is at no altar any more: nothing
    /// is shown.
    fn rite_scene(&mut self, body: EntityId, form: Option<u16>) {
        let Some(p) = self.zone.player(body) else {
            return;
        };
        let man = p.mover.mv.origin;
        let feet = man + Vec3::Z * Hull::Player.mins().z;
        let in_reach = |at: &&Vec3| stall_in_reach((**at).into(), feet.into());
        let Some(point) = self.world.altars.iter().find(in_reach).copied() else {
            return;
        };
        let stones = self.world.stones.iter().copied();
        let stone = gm_core::scene::stone_at(point, stones).unwrap_or_else(|| {
            let ahead = (point - man).truncate().normalize_or_zero();
            point + ahead.extend(0.0) * 40.0
        });
        // (The floor under the map's point, as the maps' check takes it; a point over
        // no floor: his own.)
        let (up, down) = (point + Vec3::Z * 32.0, point - Vec3::Z * 64.0);
        let under = self.world.collision().trace(Hull::Point, up, down);
        let floor = match !under.start_solid && under.fraction < 1.0 {
            true => under.end.z,
            false => feet.z,
        };
        let signature = form.and_then(|i| self.pack.abilities.get(i as usize));
        let name = match signature {
            Some(def) => gm_words::find("ability", &def.key, "name")
                .unwrap_or(&def.ability.name)
                .to_string(),
            None => w(W::RiteDoneTitle).to_string(),
        };
        let ask = SceneAsk {
            scene: RITE_ROW.to_string(),
            anchor: Anchor::Post {
                thing: stone,
                front: Vec3::new(point.x, point.y, floor),
            },
            trigger: body,
            words: vec![name],
            thing: None,
            ink: None,
            set: None,
            gift: None,
        };
        if let Err(why) = self.scene_begin(ask) {
            info!(body, why, "the rite is not shown");
        }
    }

    /// The hub is asked what it holds for `character` (its build and a reading), when
    /// the zone knows it has missed something: the answer is taken as any word of the
    /// hub's on a build (`on_build_set`). Nothing is asked while an ask for the
    /// character is out: that answer brings a reading too.
    fn read_again(&mut self, character: CharacterId) {
        let Some(link) = self.cfg.hub.clone() else {
            return;
        };
        if !self.build_asks.insert(character) {
            return;
        }
        let tx = self.event_tx.clone();
        tokio::spawn(async move {
            let result = link.build(character).await;
            if let Err(why) = &result {
                warn!(character, %why, "the hub was asked for a reading after the rite");
            }
            let _ = tx
                .send(ClientEvent::BuildSet {
                    id: 0,
                    character,
                    result,
                    tell: false,
                })
                .await;
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zone::practice::tests::a_yard;
    use gm_core::sim::HitKind;
    use gm_core::vocab::Mode;

    /// The moment is the zone's to see, and each wrong one has its sentence: away from the
    /// altar, down, on the way to another zone, a blow dealt or taken within the fight lock, a
    /// fight that goes on (its own, long after its last blow), a weapon of the rack in the
    /// hand. And the right one is right again as soon as nothing is wrong.
    #[tokio::test]
    async fn an_altar_answers_in_words_at_every_wrong_moment() {
        let (mut run, id) = a_yard(true, "soldier", Mode::Action, "sword");
        assert_eq!(run.at_altar(id), Ok(7));
        let wrong = |run: &Run, why| assert_eq!(run.at_altar(id), Err(w(why)));

        let here = run.zone.player(id).unwrap().mover.mv.origin;
        run.zone.player_mut(id).unwrap().mover.mv.origin = here + Vec3::Y * 400.0;
        wrong(&run, W::SaidRiteFarText);
        run.zone.player_mut(id).unwrap().mover.mv.origin = here;

        run.zone.player_mut(id).unwrap().alive = false;
        wrong(&run, W::SaidNotNowText);
        run.zone.player_mut(id).unwrap().alive = true;
        run.zone.set_ghost(id, true);
        wrong(&run, W::SaidNotNowText);
        run.zone.set_ghost(id, false);
        // Nobody of the hub's: a body without a character.
        assert_eq!(run.at_altar(id + 1000), Err(w(W::SaidNotNowText)));

        let lock = run.cfg.gear_after_fight.as_millis() as u32;
        let lock = run.zone.rate.ms_to_ticks(lock);
        run.zone.tick = 10 * lock;
        run.zone.player_mut(id).unwrap().fought_at = Some(9 * lock + 1);
        wrong(&run, W::SaidNotInFightText);
        run.zone.player_mut(id).unwrap().fought_at = Some(9 * lock);
        assert_eq!(run.at_altar(id), Ok(7));

        // A rack's weapon in the hand; without one the practice is no hindrance.
        let ask = |weapon: &str| control::PracticeAsk::Take {
            weapon: weapon.into(),
            off: String::new(),
        };
        run.on_practice(id, ask("greatsword"));
        assert!(run.hub_slots[&id].lent());
        wrong(&run, W::SaidPracticeWearText);
        run.on_practice(id, control::PracticeAsk::End);
        assert_eq!(run.at_altar(id), Ok(7));

        // It strikes the master, and the fight is on until one of them has it.
        let (master, _) = run.director.creatures_of(&run.zone, "yard#2")[0];
        let hit = ZoneEvent::Hit {
            attacker: id,
            target: master,
            amount: 5,
            kind: HitKind::Melee,
            absorbed: 0,
            at: Vec3::ZERO,
            matchup: None,
            ability: 0,
        };
        run.director.post_step(
            &mut run.zone,
            &fixtures::walled(&run.world, &run.fixed),
            &[hit],
        );
        assert!(run.director.engaged(id));
        wrong(&run, W::SaidBuildFightGoesOnText);
    }

    /// The rite is shown by the row `rite` where the bound body stands at an altar, with
    /// what is named in it; one who has gone from the altar when the hub's answer comes
    /// is shown nothing; and the body a scene holds is not asked for a second.
    #[tokio::test]
    async fn the_rite_is_shown_at_the_altar_and_nowhere_else() {
        let (mut run, id) = a_yard(true, "soldier", Mode::Action, "sword");
        let here = run.zone.player(id).unwrap().mover.mv.origin;
        run.zone.player_mut(id).unwrap().mover.mv.origin = here + Vec3::Y * 400.0;
        run.rite_scene(id, None);
        assert!(run.scenes.said.is_empty(), "away from the altar");
        assert!(run.zone.player(id).unwrap().staged.is_none());

        run.zone.player_mut(id).unwrap().mover.mv.origin = here;
        let form = run.pack.find("break_armor");
        assert!(form.is_some());
        run.rite_scene(id, form);
        let [(to, FromZone::Scene(start))] = &run.scenes.said[..] else {
            panic!("one scene, told to him: {:?}", run.scenes.said)
        };
        assert_eq!(*to, id);
        assert_eq!(run.pack.scenes[start.row as usize].key, RITE_ROW);
        assert_eq!(start.words, ["Break Armor"]);
        assert_eq!(start.cast.len(), 1, "he alone: nobody of a party is near");
        assert!(run.zone.player(id).unwrap().staged.is_some());
        // The frame stands on the floor under the map's point, not at the point's own
        // height (the Town's `gm_altar` is 32 units over its floor).
        let (up, down) = (here + Vec3::Z * 32.0, here - Vec3::Z * 64.0);
        let floor = run.world.collision().trace(Hull::Point, up, down).end.z;
        assert!(floor < here.z - 8.0, "the yard's point is over its floor");
        assert!((start.frame.origin[2] - floor).abs() < 0.01);

        // Held by it, he is shown no second one; without a Signature it names that he is
        // bound.
        run.rite_scene(id, None);
        assert_eq!(run.scenes.said.len(), 1);
        run.scenes_end_all();
        run.scenes.said.clear();
        run.rite_scene(id, None);
        let [(_, FromZone::Scene(start))] = &run.scenes.said[..] else {
            panic!("a scene again: {:?}", run.scenes.said)
        };
        assert_eq!(start.words, [w(W::RiteDoneTitle)]);
    }
}
