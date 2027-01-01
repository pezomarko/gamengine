//! What the simulation reported this tick (`ZoneEvent`): counters, what clients are told,
//! the hub's books.

use gm_core::tick::Tick;
use gm_core::vocab::{DamageType, Status};
use gm_net::control::{Advice, Death, Delivery, MomentKind};

use super::*;

/// Health lost over longer than this left the time to use a kit (START.md 5).
const TIME_FOR_A_KIT_MS: u32 = 3_000;

/// The one thing a death card advises, first match: a kit that was on the bar and time to
/// use it; else what answers the blow that killed.
fn advice(by: Delivery, heavy: bool, kits_left: u8, had_time: bool) -> Advice {
    match by {
        _ if kits_left > 0 && had_time => Advice::UseKit,
        Delivery::Dot => Advice::Cleanse,
        Delivery::Area => Advice::StepOut,
        Delivery::Melee if heavy => Advice::DodgeHeavy,
        Delivery::Melee => Advice::Guard,
        Delivery::Projectile => Advice::CloseIn,
    }
}

/// How many healing kits an item bar holds: `counts` and `heals` by cell, as the body
/// carries them. Two cells of one template show the same stack: it counts once.
fn kits_on(bar: &[Option<String>], counts: &[u16], heals: &[i32]) -> u8 {
    let mut kits = 0u32;
    for (cell, template) in bar.iter().enumerate() {
        let healing = heals.get(cell).is_some_and(|h| *h > 0);
        if template.is_some() && healing && !bar[..cell].contains(template) {
            kits += counts.get(cell).map_or(0, |n| u32::from(*n));
        }
    }
    kits.min(u32::from(u8::MAX)) as u8
}

impl Run {
    /// Every event of the tick's simulation step.
    pub(super) fn outcomes(&mut self, events: Vec<ZoneEvent>) {
        for ev in events {
            match ev {
                ZoneEvent::Hit {
                    kind,
                    attacker,
                    target,
                    amount,
                    absorbed,
                    at,
                    matchup,
                    ability,
                } => self.happened_hit(
                    (kind, ability),
                    (attacker, target),
                    amount,
                    absorbed,
                    at,
                    matchup,
                ),
                ZoneEvent::Impact { at, normal } => self.happened_impact(at, normal),
                ZoneEvent::Killed {
                    victim,
                    killer,
                    kind,
                    dtype,
                    heavy,
                    hurt_for,
                } => {
                    self.note_fall(victim);
                    self.happened_killed(victim, killer);
                    self.tell_death(victim, killer, kind, dtype, heavy, hurt_for);
                }
                ZoneEvent::Respawned(id) => self.happened_respawned(id),
                ZoneEvent::Parried {
                    defender, attacker, ..
                } => {
                    self.report.parries += 1;
                    self.tell_moment(defender, MomentKind::Parried, attacker);
                    self.tell_moment(attacker, MomentKind::WasParried, defender);
                }
                ZoneEvent::GuardBroken { defender, attacker } => {
                    self.report.guard_breaks += 1;
                    self.tell_moment(defender, MomentKind::GuardBroke, attacker);
                    self.tell_moment(attacker, MomentKind::BrokeGuard, defender);
                }
                ZoneEvent::Shut { attacker, target } => self.happened_shut(attacker, target),
                // (A sparring partner's: the director says what they mean, `Teaches`.)
                ZoneEvent::Refused { .. } | ZoneEvent::Missed { .. } => {}
                ZoneEvent::Staggered(_) => self.report.staggers += 1,
                ZoneEvent::StatusApplied {
                    target,
                    status,
                    source,
                    ..
                } => {
                    self.report.statuses_applied += 1;
                    // Not from `Staggered`: that one is a blow's build-up only, and names
                    // no hand; a parry's riposte staggers too.
                    if status == Status::Stagger {
                        self.tell_moment(target, MomentKind::Staggered, source);
                    }
                }
                ZoneEvent::RoundsLoaded { id, hand, rounds } => {
                    self.happened_rounds_loaded(id, hand, rounds)
                }
                ZoneEvent::ItemUsed { id, cell } => self.happened_item_used(id, cell),
                ZoneEvent::Healed {
                    target,
                    source,
                    amount,
                } => self.happened_healed(target, source, amount),
                ZoneEvent::ProjectileSpawned { .. }
                | ZoneEvent::ProjectileRemoved(_)
                | ZoneEvent::AreaSpawned { .. }
                | ZoneEvent::AreaRemoved(_)
                | ZoneEvent::Carried { .. }
                // (A blow at a body a scene holds: the scenes' own to read, `scenes.rs`.)
                | ZoneEvent::Spared { .. } => {}
            }
        }
    }

    /// `ZoneEvent::Hit`.
    pub(super) fn happened_hit(
        &mut self,
        (kind, ability): (HitKind, u16),
        (attacker, target): (EntityId, EntityId),
        amount: i32,
        absorbed: i32,
        at: Vec3,
        matchup: Option<bool>,
    ) {
        match kind {
            HitKind::Melee => self.report.hits_melee += 1,
            HitKind::Projectile => self.report.hits_projectile += 1,
            HitKind::Area => self.report.hits_area += 1,
            HitKind::Dot => self.report.hits_dot += 1,
        }
        let amount = amount.max(0) as u64;
        if attacker != target
            && let Some(s) = self.sessions.get_mut(&attacker)
        {
            s.damage_dealt += amount;
            s.hits_landed += 1;
            self.first_blow(attacker, target);
        }
        if let Some(s) = self.sessions.get_mut(&target) {
            s.damage_taken += amount;
        }
        // Everyone is told what landed and whose hand it was: the attacker's number
        // large over the body it hit, the others' small, the target's not at all
        // (LOOK.md 13.8, 13.13).
        for s in self.sessions.values() {
            s.send_control(FromZone::Hit {
                attacker,
                target,
                amount: amount.min(u16::MAX as u64) as u16,
                absorbed: absorbed.clamp(0, u16::MAX as i32) as u16,
                at: at.to_array(),
                matchup,
                ability,
            });
        }
    }

    /// The journey's first stage (START.md 5): the first blow a character lands on a
    /// training dummy, in the map of the trial `arrival`, passes it; where the map posts no
    /// dummy, the first on any other body. However it was struck (inside the practice
    /// ground, with the open kit: the rule that a practising body passes no trial is not
    /// this trial's). Reported to the hub once a
    /// body, not once a blow; the report is repeated until the hub answers, and a body
    /// whose report the hub never took reports its next blow (`on_trial_answered`). In
    /// another map nothing is sent: the hub takes a trial only from a zone of its map,
    /// and a first blow in the dungeon leaves the stage for the town.
    fn first_blow(&mut self, attacker: EntityId, target: EntityId) {
        let dummy = |def: &gm_core::build::CreatureDef| def.still && !def.npc;
        let struck = match self.director.kind_of(target) {
            gm_ai::BodyKind::Creature { def } => self.pack.creatures.get(def as usize),
            _ => None,
        };
        let Some(slot) = self.hub_slots.get_mut(&attacker) else {
            return;
        };
        if slot.arrival_reported || slot.journey.has(control::ARRIVAL) {
            return;
        }
        let here = self
            .pack
            .trials
            .iter()
            .any(|t| t.key == control::ARRIVAL && t.map == self.world.name);
        // The task is a dummy: a blow on somebody else is not it ("Strike a training dummy").
        let posts = &self.world.creature_posts;
        let mut posted = posts.iter().filter_map(|p| self.pack.creature(&p.creature));
        if !here || (!struck.is_some_and(dummy) && posted.any(|(_, def)| dummy(def))) {
            return;
        }
        slot.arrival_reported = true;
        info!(
            body = attacker,
            character = slot.character,
            "the first blow"
        );
        self.report_pass(attacker, control::ARRIVAL.to_string(), 0, None);
    }

    /// A bullet's mark (MODES.md 10.2): everyone in the zone may see the wall.
    /// `ZoneEvent::Impact`.
    pub(super) fn happened_impact(&mut self, at: Vec3, normal: Vec3) {
        for s in self.sessions.values() {
            s.send_control(FromZone::Impact {
                at: at.to_array(),
                normal: normal.to_array(),
            });
        }
    }

    /// `ZoneEvent::Killed`.
    pub(super) fn happened_killed(&mut self, victim: EntityId, killer: EntityId) {
        self.report.kills += 1;
        let team = self.zone.player(killer).map_or(0, |p| p.team()) as usize;
        self.report.team_kills[team.min(2)] += 1;
        for s in self.sessions.values() {
            s.send_control(FromZone::Killed { victim, killer });
        }
        if self.hub_slots.contains_key(&victim) {
            self.fell.insert(victim);
        }
    }

    /// How it died, to the one who died (START.md 5), after the `Killed` everyone gets. A
    /// mind has no session and is told nothing.
    fn tell_death(
        &self,
        victim: EntityId,
        killer: EntityId,
        kind: HitKind,
        dtype: DamageType,
        heavy: bool,
        hurt_for: Tick,
    ) {
        let Some(s) = self.sessions.get(&victim) else {
            return;
        };
        let by = match kind {
            HitKind::Melee => Delivery::Melee,
            HitKind::Projectile => Delivery::Projectile,
            HitKind::Area => Delivery::Area,
            HitKind::Dot => Delivery::Dot,
        };
        let kits_left = match (self.hub_slots.get(&victim), self.zone.player(victim)) {
            (Some(slot), Some(p)) => kits_on(&slot.bar, &p.mover.bar, &p.bar_heals),
            _ => 0,
        };
        let had_time = hurt_for > self.cfg.rate.ms_to_ticks(TIME_FOR_A_KIT_MS);
        s.send_control(FromZone::Death(Death {
            killer,
            by,
            dtype,
            heavy,
            advice: advice(by, heavy, kits_left, had_time),
            kits_left,
            bandages: self.door_fills(victim),
        }));
    }

    /// Whether the bandages `body` used are given back where it gets up (START.md 5,
    /// 2026-12-25): at the dungeon's door, to an unbound character of a hub's. After the first
    /// try at the Warden a new player had none, and no coin for one.
    fn door_fills(&self, body: EntityId) -> bool {
        self.cfg.arrive_at_entry
            && self.cfg.hub.is_some()
            && self.zone.content.start.kits > 0
            && self
                .hub_slots
                .get(&body)
                .is_some_and(|slot| !slot.journey.bound)
    }

    /// It got up there: the hub fills them, and the body carries what its reading says.
    fn risen_at_the_door(&mut self, id: EntityId) {
        if !self.fell.remove(&id) || !self.door_fills(id) {
            return;
        }
        let (Some(link), Some(slot)) = (self.cfg.hub.clone(), self.hub_slots.get(&id)) else {
            return;
        };
        let (character, tx) = (slot.character, self.event_tx.clone());
        tokio::spawn(async move {
            let result = link.risen(character).await;
            if let Err(why) = &result {
                warn!(character, %why, "the bandages of the dungeon's door");
            }
            let _ = tx
                .send(ClientEvent::Worn {
                    id,
                    character,
                    item: 0,
                    result,
                    tell: false,
                })
                .await;
        });
    }

    /// A moment of `body`'s fight with `other`, if a client drives `body`.
    fn tell_moment(&self, body: EntityId, kind: MomentKind, other: EntityId) {
        if let Some(s) = self.sessions.get(&body) {
            s.send_control(FromZone::Moment { kind, other });
        }
    }

    /// `ZoneEvent::Respawned`.
    pub(super) fn happened_respawned(&mut self, id: EntityId) {
        // A creature or a companion back on its feet looks as it did. (Told like a hub's
        // character it was told naked: until 2026-12-24 the beaten sparring master stood up
        // as somebody else, with nothing in his hands, and so did a risen squad.)
        let kind = self.director.kind_of(id);
        if kind != gm_ai::BodyKind::Human {
            let look = self.driven_look(id, kind);
            for s in self.sessions.values() {
                s.send_control(FromZone::Look { id, look });
            }
            return;
        }
        // On land it stands at the rest place nearest to where it fell (WORLD.md 5).
        self.stand_at_rest(id);
        // The client's prediction switches to whatever build the respawn applied.
        let mut wears = None;
        if let (Some(s), Some(p)) = (self.sessions.get_mut(&id), self.zone.player(id)) {
            s.send_control(FromZone::BuildApplied(p.sheet.build.clone()));
            // A respec to another frame shows the mannequin; back, the model.
            let now = s.wears(p.frame());
            if now != s.announced {
                s.announced = now;
                wears = Some((s.name.clone(), p.team(), now));
            }
        }
        // A respec may hold another weapon (the primary's prop, LOOK.md 6.1):
        // everyone is told either way, in one message or the other.
        let look = look_of(
            &self.cfg.looks,
            &self.pack,
            &self.zone,
            &self.hub_slots,
            &self.sheaths,
            id,
        );
        if let Some((name, team, model)) = wears {
            let body = self.zone.player(id).and_then(|p| p.body());
            for s in self.sessions.values() {
                s.send_control(FromZone::PlayerInfo {
                    id,
                    name: name.clone(),
                    team,
                    model,
                    kind: BodyKind::Human,
                    look,
                    body,
                });
            }
        } else {
            for s in self.sessions.values() {
                s.send_control(FromZone::Look { id, look });
            }
        }
        // The build the respawn applied may choose otherwise among its weapon's
        // primaries (GEAR.md 2): the kit is compiled again with what is worn.
        let templates = self
            .hub_slots
            .get(&id)
            .map(|h| h.templates().clone())
            .unwrap_or_default();
        self.refit(id, &templates);
        // What it carries, counted for the body it is now: an encounter that raises its
        // dead makes a new body of each (`Zone::revive`), with an empty item bar and
        // nothing behind its guns until the hub's next reading, and a build worn at the
        // respawn may hold other guns.
        self.restock(id);
        self.risen_at_the_door(id);
        // A practising body's client is told its state again: what the rack lends
        // follows the style (START.md 3.3).
        self.practice_after_build(id);
    }

    /// Rounds loaded and kits used (MODES.md 11.2, 11.3): the simulation spent
    /// them; the hub's books follow, and its reading after is adopted as any.
    /// `ZoneEvent::RoundsLoaded`.
    pub(super) fn happened_rounds_loaded(&mut self, id: EntityId, hand: u8, rounds: u16) {
        // Shot is free in the practice ground (START.md 3.3), a rack's gun's and the
        // body's own: nothing is taken from the hub's stack, and the reserve is whole
        // again.
        if self.hub_slots.get(&id).is_some_and(|s| s.practising()) {
            self.practice_reserve(id);
            return;
        }
        let spent = self.zone.player(id).and_then(|p| {
            let kit = &p.sheet.kit;
            let slot = if hand == 0 {
                kit.primary
            } else {
                kit.secondary
            };
            kit.abilities[slot? as usize]
                .ammo_stack()
                .map(str::to_string)
        });
        if let Some(template) = spent {
            consume_stack(
                &self.cfg,
                &mut self.hub_slots,
                &self.event_tx,
                id,
                |s| s.template == template,
                rounds as u32,
            );
        }
    }

    /// `ZoneEvent::ItemUsed`.
    pub(super) fn happened_item_used(&mut self, id: EntityId, cell: u8) {
        // Nothing costs anything in the practice ground (START.md 3.3): a kit used
        // there heals and is not spent; the bar counts what the hub holds again.
        if self.hub_slots.get(&id).is_some_and(|s| s.practising()) {
            self.restock(id);
            return;
        }
        // One of the cell's stack (LOOK.md 3.2), by the bar the slot holds.
        // Said in the log (MODES.md 11.3): a reload is not, an item is rarer
        // and what a player asks about.
        let Some(template) = self
            .hub_slots
            .get(&id)
            .and_then(|s| s.bar.get(cell as usize).cloned().flatten())
        else {
            warn!(
                body = id,
                cell, "item used from a cell the bar has nothing on"
            );
            return;
        };
        let left = self.hub_slots.get(&id).map_or(0, |s| {
            s.stacks
                .iter()
                .filter(|s| s.template == template)
                .map(|s| s.quantity)
                .sum::<u32>()
        });
        info!(
            body = id,
            character = self.hub_slots.get(&id).map(|s| s.character),
            cell = cell + 1,
            template,
            left = left.saturating_sub(1),
            "item used"
        );
        consume_stack(
            &self.cfg,
            &mut self.hub_slots,
            &self.event_tx,
            id,
            |s| s.template == template,
            1,
        );
    }

    /// `ZoneEvent::Healed`.
    pub(super) fn happened_healed(&mut self, target: EntityId, source: EntityId, amount: i32) {
        // Everyone is told what the Regen gave and whose it was: the healer's green
        // number large over the body, the others' small, the healed body's not at
        // all, since its own health says it (LOOK.md 13.8, 13.13). A Regen on the own
        // body is still told: the others see it.
        if source == target && self.sessions.len() <= 1 {
            return;
        }
        for s in self.sessions.values() {
            s.send_control(FromZone::Healed {
                source,
                target,
                amount: amount.clamp(0, u16::MAX as i32) as u16,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// START.md 5: the first match wins, the kit before what answers the blow.
    #[test]
    fn the_advice_is_the_first_match() {
        use Delivery::*;
        for (by, heavy, kits, had_time, expect) in [
            (Melee, false, 2, true, Advice::UseKit),
            (Dot, false, 1, true, Advice::UseKit),
            (Melee, false, 2, false, Advice::Guard),
            (Melee, false, 0, true, Advice::Guard),
            (Melee, true, 0, true, Advice::DodgeHeavy),
            (Dot, false, 0, true, Advice::Cleanse),
            (Area, false, 0, false, Advice::StepOut),
            (Projectile, false, 3, false, Advice::CloseIn),
        ] {
            let got = advice(by, heavy, kits, had_time);
            assert_eq!(got, expect, "{by:?} heavy {heavy} kits {kits} {had_time}");
        }
    }

    #[test]
    fn a_kit_on_two_cells_counts_once_and_what_heals_nothing_is_no_kit() {
        let bar = ["kit", "ball", "kit", "salve"].map(|t| Some(t.to_string()));
        assert_eq!(kits_on(&bar, &[3, 30, 3, 2], &[50, 0, 50, 20]), 5);
        assert_eq!(kits_on(&bar, &[300, 0, 300, 0], &[50, 0, 50, 0]), 255);
        assert_eq!(kits_on(&[], &[0; 4], &[0; 4]), 0);
        assert_eq!(kits_on(&[None, None], &[3, 3], &[50, 50]), 0);
    }
}
