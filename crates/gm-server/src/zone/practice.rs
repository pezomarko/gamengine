//! The practice ground (START.md 3.3): inside a `gm_area` marked `practice` a body
//! may lift the ladder's locks, take a weapon from a `gm_rack` in place of its own and
//! try that weapon's Essence form, all of it the zone's alone: nothing is made at the
//! hub, so nothing can leave.
//!
//! The state is `HubSlot::practice`. Everything that plays or shows what a body holds
//! reads it through the slot (`templates`, `locked_played`, `essence_played`), so the kit
//! and what everybody sees follow it and one `refit` puts the own things back. A weapon of
//! the rack has no make: the gear term's edge is nought while it is held. Shot is free:
//! the reserve behind a firearm is its stack's cap, and a reload takes nothing from the
//! hub's stack.
//!
//! It ends by the ask, and by itself for a body that is dead, on its way to another zone
//! or outside every practice ground (looked at once a tick); a body that leaves the zone
//! takes its slot along.
//!
//! **Practising proves nothing, for anybody.** A practising body that hurts a creature of
//! an encounter with a trial, is hurt by one, puts a status on one, or mends or puts a
//! status on somebody who fights one, marks that fight: when the encounter is cleared the
//! verdict of every candidate is `TrialFailure::Practised`, whatever the ledger says, and
//! nothing is reported to the hub (nobody passes a stage on a kit nobody has earned,
//! their own or a friend's). A bolt or an area launched while practising marks as long
//! as it lasts, and so does a body for as long as it carries a status a practising body
//! put on it. The mark goes when the encounter is reset or cleared. A kit used while
//! practising is not spent either.
//!
//! `Look` begins nothing: it answers what hangs on the racks in reach, everything any style's
//! hands hold, each with why these hands cannot take it now and what it would bring this
//! body (`RackThing`). The rack's window is drawn from that.

use gm_core::matrix::Gear;
use gm_hub_proto::protocol::PLACES;
use gm_net::control::{Brings, PracticeAsk, PracticeState, RackNo, RackThing};

use super::words::{W, w};
use super::*;

/// The right hand's and the left hand's place among the six (`PLACE_NAMES`).
const RIGHT: usize = 0;
const LEFT: usize = 1;
/// The reserve behind a practising body's firearm whose stack the content does not know.
const RESERVE: u16 = 30;

/// The practice state of a hub's body (`HubSlot::practice`).
#[derive(Clone, Debug)]
pub(super) struct Practice {
    /// The rack's weapon in the right hand and the rack's piece in the left, template
    /// keys; empty: the own.
    weapon: String,
    off: String,
    /// The Essence form of the weapon in the right hand is shown as the signature.
    form: bool,
    /// The six templates as the body plays them: the own with the hands lent. A weapon
    /// of the rack that takes both hands leaves the left empty.
    hands: [String; PLACES],
    /// The gear term of the hub's reading, as the hub made it: put back at the end.
    gear: Gear,
    /// The rounds in the body's own firearms as practice found them, by ability
    /// (`HubSlot::rounds` and the guns in hand at the beginning): what they hold again
    /// at the end, however many were shot and loaded here.
    rounds: Vec<(u16, u8)>,
}

impl Practice {
    /// The gear term a practising body plays: a weapon of the rack has no make (no edge,
    /// no status on its blows, the stamina its blows cost as written), and neither has a
    /// piece of the rack in the left hand. What the armour takes off stands.
    fn played(&self) -> Gear {
        let mut gear = self.gear;
        if !self.weapon.is_empty() {
            gear.dealt = Gear::NONE.dealt;
            gear.on_hit = None;
            gear.status_dealt = Gear::NONE.status_dealt;
            gear.stamina_blows = Gear::NONE.stamina_blows;
        }
        if !self.off.is_empty() {
            gear.stamina_block = Gear::NONE.stamina_block;
        }
        gear
    }

    /// The six with the hands lent (`hands`), from what the body wears.
    fn dress(&mut self, looks: &gm_content::looks::Looks, worn: &[String; PLACES]) {
        self.hands = worn.clone();
        if !self.weapon.is_empty() {
            self.hands[RIGHT] = self.weapon.clone();
            if two_handed(looks, &self.weapon) {
                self.hands[LEFT].clear();
            }
        }
        if !self.off.is_empty() {
            self.hands[LEFT] = self.off.clone();
        }
    }
}

impl HubSlot {
    pub(super) fn practising(&self) -> bool {
        self.practice.is_some()
    }

    /// Whether a hand holds something of the rack.
    pub(super) fn lent(&self) -> bool {
        self.practice
            .as_ref()
            .is_some_and(|p| !p.weapon.is_empty() || !p.off.is_empty())
    }

    /// The six templates a practising body plays, in place of the hub's reading.
    pub(super) fn practice_hands(&self) -> Option<&[String; PLACES]> {
        self.practice.as_ref().map(|p| &p.hands)
    }

    /// The cells the kit keeps shut (SKILLS.md 5): the ladder's, and none in practice.
    pub(super) fn locked_played(&self) -> u8 {
        if self.practising() { 0 } else { self.locked }
    }

    /// The Essence the kit is compiled with (`gm_content::worn::essence_of`): its form,
    /// and whether the weapon in the right hand holds it. In practice with the form
    /// asked for: the form of the weapon in hand, whatever the character's own Essence
    /// is; with a weapon of the rack and no such ask: the own Essence is not in hand.
    pub(super) fn essence_played(
        &self,
        looks: &gm_content::looks::Looks,
        templates: &[String],
    ) -> Option<(String, bool)> {
        let own = |in_hand: bool| {
            self.essence
                .as_ref()
                .map(|e| (e.form.clone(), e.in_hand && in_hand))
        };
        match &self.practice {
            Some(p) if p.form => templates
                .get(RIGHT)
                .and_then(|t| form_of(looks, t))
                .map(|form| (form.to_string(), true))
                .or_else(|| own(false)),
            Some(p) => own(p.weapon.is_empty()),
            None => own(true),
        }
    }

    /// The gear term the hub read for this body (`body`: what the body plays, which in
    /// practice with a weapon of the rack is less).
    pub(super) fn hub_gear(&self, body: Gear) -> Gear {
        self.practice.as_ref().map_or(body, |p| p.gear)
    }

    /// A reading of the hub came (`slot.worn` is the reading's already): the practice
    /// keeps what it lent over the new own things. The gear term the body plays.
    pub(super) fn read_gear(&mut self, looks: &gm_content::looks::Looks, gear: Gear) -> Gear {
        let Some(p) = &mut self.practice else {
            return gear;
        };
        p.gear = gear;
        p.dress(looks, &self.worn);
        p.played()
    }
}

/// A template's look, by key.
fn template<'a>(
    looks: &'a gm_content::looks::Looks,
    key: &str,
) -> Option<&'a gm_content::looks::TemplateLook> {
    looks.templates.iter().find(|t| t.key == key)
}

fn two_handed(looks: &gm_content::looks::Looks, key: &str) -> bool {
    template(looks, key).is_some_and(|t| t.held == "two")
}

/// The form the Essence would take in the weapon `key` (SKILLS.md 4), if it takes one.
fn form_of<'a>(looks: &'a gm_content::looks::Looks, key: &str) -> Option<&'a str> {
    let model = template(looks, key)?.model.as_deref()?;
    gm_content::worn::form_for(looks, model)
}

/// What a body is told of a thing the rack does not lend it.
enum NotLent {
    /// No weapon of the content, or not this rack's.
    Unknown,
    /// A firearm, and the body's style is not the first-person one.
    Gun,
    /// The first-person style's hands hold only what shoots.
    Shoots,
}

/// The marks of the rule that a fight a practising body took part in passes no trial.
#[derive(Default)]
pub(super) struct Marks {
    /// `(encounter, human)`: the fight with the encounter of that post's name is marked
    /// until the encounter is reset or cleared; `human` is who practised in it first.
    fights: Vec<(String, EntityId)>,
    /// `(bolt or area, owner)`: launched by a practising body and still there.
    live: Vec<(EntityId, EntityId)>,
    /// `(carrier, source, status)`: a status a practising body put on another body,
    /// for as long as that body carries it.
    boons: Vec<(EntityId, EntityId, gm_core::vocab::Status)>,
}

impl Marks {
    /// Who practised in the fight with `encounter`, if anybody did.
    pub(super) fn marked(&self, encounter: &str) -> Option<EntityId> {
        self.fights
            .iter()
            .find(|(e, _)| e == encounter)
            .map(|(_, human)| *human)
    }

    /// The encounter was reset or cleared: its marks go.
    pub(super) fn over(&mut self, encounter: &str) {
        self.fights.retain(|(e, _)| e != encounter);
    }
}

impl Run {
    /// `ClientEvent::Practice`: always answered with `Practice`, the state or the
    /// refusal's sentence.
    pub(super) fn on_practice(&mut self, id: EntityId, ask: PracticeAsk) {
        let told = match ask {
            PracticeAsk::Look => {
                let shelf = self.may_practise(id).and_then(|_| {
                    let far = || w(W::SaidPracticeRackFarText).to_string();
                    self.shelf(id).ok_or_else(far)
                });
                if let Some(session) = self.sessions.get(&id) {
                    session.send_control(FromZone::Rack(shelf));
                }
                return;
            }
            // The end is never refused; a body that was not practising is told so too.
            PracticeAsk::End if self.hub_slots.get(&id).is_some_and(|s| s.practising()) => {
                self.practise(id, None);
                return;
            }
            PracticeAsk::End => Ok(None),
            // (`practise` tells the state.)
            ask => match self.practice_ask(id, ask) {
                Ok(()) => return,
                Err(why) => Err(why),
            },
        };
        if let Some(session) = self.sessions.get(&id) {
            session.send_control(FromZone::Practice(told));
        }
    }

    /// `Begin`, `Take` and `Form`: each begins the practice when it has not begun.
    pub(super) fn practice_ask(&mut self, id: EntityId, ask: PracticeAsk) -> Result<(), String> {
        let mut next = self.may_practise(id)?;
        match ask {
            PracticeAsk::Begin | PracticeAsk::End | PracticeAsk::Look => {}
            PracticeAsk::Take { weapon, off } => self.take(id, &mut next, weapon, off)?,
            PracticeAsk::Form(on) => {
                next.form = on;
                let right = self.right_hand(id, &next);
                if on && self.form_index(&right).is_none() {
                    return Err(w(W::SaidPracticeNoSignatureText).into());
                }
            }
        }
        self.practise(id, Some(next));
        Ok(())
    }

    /// Whether `id` may practise now, and the state it has or begins with: a hub's
    /// character, alive and in person, inside a practice ground, and in no fight with
    /// something that fights back (blows on what only stands lock nothing: a weapon is
    /// taken from the rack with the last swing at a dummy still in the air).
    fn may_practise(&self, id: EntityId) -> Result<Practice, String> {
        let none_here = || w(W::SaidPracticeNoneHereText).to_string();
        let slot = self.hub_slots.get(&id).ok_or_else(none_here)?;
        let p = self
            .zone
            .player(id)
            .filter(|p| p.alive && !p.ghost)
            .ok_or_else(|| w(W::SaidNotNowText).to_string())?;
        if !self.world.areas.iter().any(|a| a.practice) {
            return Err(none_here());
        }
        if !self.in_practice_ground(p.mover.mv.origin) {
            return Err(w(W::SaidPracticeOutsideText).into());
        }
        if self.director.fighting(id) {
            return Err(w(W::SaidPracticeFightText).into());
        }
        Ok(slot.practice.clone().unwrap_or_else(|| Practice {
            weapon: String::new(),
            off: String::new(),
            form: false,
            hands: slot.worn.clone(),
            gear: p.gear,
            rounds: rounds_noted(slot.rounds.clone(), p),
        }))
    }

    fn in_practice_ground(&self, at: Vec3) -> bool {
        self.world
            .areas
            .iter()
            .any(|a| a.practice && a.contains(at))
    }

    /// `Take`: both hands as asked (empty: the own again). What is taken is of a rack in
    /// reach, and fits the hands: the style's (the first-person one holds what shoots,
    /// the others no firearm), and a piece in the left only beside a one-handed weapon.
    fn take(
        &self,
        id: EntityId,
        next: &mut Practice,
        weapon: String,
        off: String,
    ) -> Result<(), String> {
        if !weapon.is_empty() || !off.is_empty() {
            let lends = self
                .rack_lends(id)
                .ok_or_else(|| w(W::SaidPracticeRackFarText).to_string())?;
            for (key, left) in [(&weapon, false), (&off, true)] {
                if key.is_empty() {
                    continue;
                }
                let of_hand =
                    template(&self.cfg.looks, key).is_some_and(|t| (t.kind == "shield") == left);
                if !of_hand || !lends.contains(key) {
                    return Err(match self.why_not_lent(id, key) {
                        NotLent::Gun => w(W::SaidBuildGunStyleText),
                        NotLent::Shoots => w(W::SaidPracticeNeedsShotText),
                        NotLent::Unknown => w(W::SaidPracticeNotOnRackText),
                    }
                    .into());
                }
            }
        }
        next.weapon = weapon;
        next.off = off;
        if !next.off.is_empty() && two_handed(&self.cfg.looks, &self.right_hand(id, next)) {
            return Err(w(W::SaidPracticeTwoHandsText).into());
        }
        Ok(())
    }

    /// The template in the right hand of `id` with `practice`: the rack's, else its own.
    fn right_hand(&self, id: EntityId, practice: &Practice) -> String {
        if !practice.weapon.is_empty() {
            return practice.weapon.clone();
        }
        self.hub_slots
            .get(&id)
            .map_or_else(String::new, |s| s.worn[RIGHT].clone())
    }

    /// The form of the weapon `key`, as an index into the pack.
    fn form_index(&self, key: &str) -> Option<u16> {
        form_of(&self.cfg.looks, key).and_then(|form| self.pack.find(form))
    }

    /// Whether the body's build holds the weapon `t` (GEAR.md 2, 5.1): a primary of the
    /// pack swings its model and the style's hands hold that.
    fn holds(&self, build: &Build, t: &gm_content::looks::TemplateLook) -> bool {
        let Some(model) = &t.model else {
            return false;
        };
        self.cfg
            .looks
            .abilities
            .iter()
            .filter(|a| !a.retired && a.prop.as_ref() == Some(model))
            .filter_map(|a| self.pack.find(&a.key))
            .filter_map(|i| self.pack.abilities.get(i as usize))
            .any(|def| {
                def.slot == gm_core::build::Slot::Primary && !def.creature && build.mode.holds(def)
            })
    }

    /// The racks in reach of `id`; `None`: there is none.
    fn racks_near(&self, id: EntityId) -> Option<Vec<&gm_bsp::Rack>> {
        let p = self.zone.player(id)?;
        let feet = p.mover.mv.origin + Vec3::Z * Hull::Player.mins().z;
        let racks: Vec<&gm_bsp::Rack> = self
            .world
            .racks
            .iter()
            .filter(|r| stall_in_reach(r.origin.into(), feet.into()))
            .collect();
        (!racks.is_empty()).then_some(racks)
    }

    /// The templates of `kind` that hang on `racks` for any hands at all: what the content
    /// has a model for, of a rack's own family where it names one.
    fn hangs<'a>(
        &'a self,
        racks: &'a [&'a gm_bsp::Rack],
        kind: &'a str,
    ) -> impl Iterator<Item = &'a gm_content::looks::TemplateLook> {
        let of_a_rack = move |t: &gm_content::looks::TemplateLook| {
            racks.iter().any(|r| {
                r.family.is_empty() || r.family == t.key || Some(&r.family) == t.model.as_ref()
            })
        };
        self.cfg
            .looks
            .templates
            .iter()
            .filter(move |t| t.kind == kind && !t.retired && t.model.is_some() && of_a_rack(t))
            .filter(|t| t.kind != "weapon" || t.held != "left")
    }

    /// What the racks in reach of `id` lend it (`PracticeState::rack`): the weapons the
    /// content has a model and an attack for that its style's hands hold, then (out of
    /// the first-person style, whose left hand guards nothing) the pieces for the left
    /// hand; of a rack's own family where it names one. `None`: no rack in reach.
    fn rack_lends(&self, id: EntityId) -> Option<Vec<String>> {
        let build = &self.zone.player(id)?.sheet.build;
        let racks = self.racks_near(id)?;
        let gun = build.mode == gm_core::vocab::Mode::Fps;
        let weapons = self
            .hangs(&racks, "weapon")
            .filter(|t| self.holds(build, t));
        let pieces = self.hangs(&racks, "shield").filter(|_| !gun);
        Some(weapons.chain(pieces).map(|t| t.key.clone()).collect())
    }

    /// Everything that hangs on the racks in reach of `id` that some style's hands hold,
    /// and what each would be to this body: what `Take` gives first, the weapons before the
    /// pieces for the left hand, then what these hands cannot take now, with why. `None`: no
    /// rack in reach.
    fn shelf(&self, id: EntityId) -> Option<Vec<RackThing>> {
        use gm_core::vocab::Mode;
        let build = &self.zone.player(id)?.sheet.build;
        let hands = self.hub_slots.get(&id)?.templates();
        let racks = self.racks_near(id)?;
        let in_style = |mode: Mode, t: &gm_content::looks::TemplateLook| {
            let mut b = build.clone();
            b.mode = mode;
            self.holds(&b, t)
        };
        let weapons = self
            .hangs(&racks, "weapon")
            .filter(|t| in_style(Mode::Action, t) || in_style(Mode::Fps, t))
            .map(|t| (t, (!self.holds(build, t)).then_some(RackNo::Style)));
        let gun = build.mode == Mode::Fps;
        let full = two_handed(&self.cfg.looks, &hands[RIGHT]);
        let pieces = self.hangs(&racks, "shield").map(|t| {
            let no = match (gun, full) {
                (true, _) => Some(RackNo::Style),
                (false, true) => Some(RackNo::BothHands),
                (false, false) => None,
            };
            (t, no)
        });
        let mut shelf: Vec<RackThing> = weapons
            .chain(pieces)
            .map(|(t, no)| RackThing {
                template: t.key.clone(),
                left: t.kind == "shield",
                both: t.held == "two",
                no,
                brings: match no {
                    Some(RackNo::Style) => Brings::default(),
                    _ => self.brings(build, t, &hands[LEFT]),
                },
            })
            .collect();
        shelf.sort_by_key(|t| match t.no {
            None => 0,
            Some(RackNo::BothHands) => 1,
            Some(RackNo::Style) => 2,
        });
        Some(shelf)
    }

    /// What `t` in the hand it goes into puts on the bar of a body with `build`: a weapon
    /// beside what is in the left hand (`left`; a shield's bash stands over the weapon's
    /// own second move, BODIES.md 3.4), a piece for the left hand by itself.
    fn brings(&self, build: &Build, t: &gm_content::looks::TemplateLook, left: &str) -> Brings {
        let mut hands: [String; PLACES] = Default::default();
        let piece = t.kind == "shield";
        if piece {
            hands[LEFT] = t.key.clone();
        } else {
            hands[RIGHT] = t.key.clone();
            if t.held != "two" {
                hands[LEFT] = left.to_string();
            }
        }
        let worn = gm_content::worn::worn_of(&self.cfg.looks, &self.pack, build, &hands);
        match piece {
            true => Brings {
                second: worn.secondary,
                guard: worn.guard,
                ..Brings::default()
            },
            // (A weapon with no second move of its own leaves the build's.)
            false => Brings {
                attack: worn.primary,
                second: worn.secondary.or(Some(build.secondary)),
                guard: None,
                skill: worn.spell,
                signature: self.form_index(&t.key),
            },
        }
    }

    /// Why the rack in reach does not lend `key` to `id`.
    fn why_not_lent(&self, id: EntityId, key: &str) -> NotLent {
        let Some(t) = template(&self.cfg.looks, key).filter(|t| t.kind == "weapon") else {
            return NotLent::Unknown;
        };
        let Some(build) = self.zone.player(id).map(|p| &p.sheet.build) else {
            return NotLent::Unknown;
        };
        // What the other styles' hands would hold of it.
        let other = |mode| {
            let mut b = build.clone();
            b.mode = mode;
            self.holds(&b, t)
        };
        use gm_core::vocab::Mode;
        match build.mode {
            Mode::Fps if other(Mode::Action) => NotLent::Shoots,
            Mode::Fps => NotLent::Unknown,
            _ if other(Mode::Fps) => NotLent::Gun,
            _ => NotLent::Unknown,
        }
    }

    /// The practice state of `id` becomes `next` (`None`: it ends), and the body, its
    /// client and everybody are brought to it: the gear term, the kit (`refit`: the
    /// client's `Worn`), the reserves, the look (`Look`, to everyone, when it changed),
    /// and last the state itself (`Practice`, to its client). At the end the own weapon,
    /// the ladder's locks, the hub's gear term and stacks are back, and each of the
    /// body's own firearms holds the rounds it held when the practice began.
    pub(super) fn practise(&mut self, id: EntityId, next: Option<Practice>) {
        let before = look_of(
            &self.cfg.looks,
            &self.pack,
            &self.zone,
            &self.hub_slots,
            &self.sheaths,
            id,
        );
        let Some(slot) = self.hub_slots.get_mut(&id) else {
            return;
        };
        let was = slot.practice.take();
        let (gear, ended) = match (next, was) {
            (Some(mut next), _) => {
                next.dress(&self.cfg.looks, &slot.worn);
                if next.form && form_of(&self.cfg.looks, &next.hands[RIGHT]).is_none() {
                    next.form = false;
                }
                let gear = next.played();
                slot.practice = Some(next);
                (gear, None)
            }
            (None, Some(was)) => {
                slot.rounds = was.rounds.clone();
                (was.gear, Some(was.rounds))
            }
            (None, None) => return,
        };
        let templates = slot.templates().clone();
        let character = slot.character;
        self.zone.set_gear(id, gear);
        self.refit(id, &templates);
        self.restock(id);
        if let Some(rounds) = &ended
            && let Some(p) = self.zone.player_mut(id)
        {
            rounds_kept(rounds, p);
        }
        let look = look_of(
            &self.cfg.looks,
            &self.pack,
            &self.zone,
            &self.hub_slots,
            &self.sheaths,
            id,
        );
        if look != before {
            for s in self.sessions.values() {
                s.send_control(FromZone::Look { id, look });
            }
        }
        let state = self.practice_state(id);
        info!(
            character,
            body = id,
            practising = state.is_some(),
            weapon = state.as_ref().map_or("", |s| s.weapon.as_str()),
            off = state.as_ref().map_or("", |s| s.off.as_str()),
            form = ?state.as_ref().and_then(|s| s.form),
            "practice"
        );
        if let Some(s) = self.sessions.get(&id) {
            s.send_control(FromZone::Practice(Ok(state)));
        }
    }

    /// The practice state of `id` as its client is told it; `None`: not practising.
    pub(super) fn practice_state(&self, id: EntityId) -> Option<PracticeState> {
        let practice = self.hub_slots.get(&id)?.practice.as_ref()?;
        let signature = self.zone.player(id).and_then(|p| p.worn.signature);
        Some(PracticeState {
            weapon: practice.weapon.clone(),
            off: practice.off.clone(),
            form: signature.filter(|_| practice.form),
            rack: self.rack_lends(id).unwrap_or_default(),
        })
    }

    /// Before a kit is fitted (`refit`): a weapon of the rack that the body's style no
    /// longer holds goes back (a change of style while practising), and with it a piece
    /// a two-handed own weapon leaves no hand for. The six to fit, when that changed
    /// them. Silent: the change of build that caused it tells the state after
    /// (`practice_after_build`).
    pub(super) fn lent_fits(&mut self, id: EntityId) -> Option<[String; PLACES]> {
        let slot = self.hub_slots.get(&id)?;
        let practice = slot.practice.as_ref()?;
        let build = &self.zone.player(id)?.sheet.build;
        let gun = build.mode == gm_core::vocab::Mode::Fps;
        let keeps_weapon = practice.weapon.is_empty()
            || template(&self.cfg.looks, &practice.weapon).is_some_and(|t| self.holds(build, t));
        let right = if keeps_weapon && !practice.weapon.is_empty() {
            &practice.weapon
        } else {
            &slot.worn[RIGHT]
        };
        let keeps_off = practice.off.is_empty() || (!gun && !two_handed(&self.cfg.looks, right));
        if keeps_weapon && keeps_off {
            return None;
        }
        let slot = self.hub_slots.get_mut(&id)?;
        let practice = slot.practice.as_mut()?;
        if !keeps_weapon {
            practice.weapon.clear();
        }
        if !keeps_off {
            practice.off.clear();
        }
        practice.dress(&self.cfg.looks, &slot.worn);
        let gear = practice.played();
        let hands = practice.hands.clone();
        self.zone.set_gear(id, gear);
        Some(hands)
    }

    /// After a build went into a practising body (`happened_respawned`): its client is
    /// told the state again, since what the rack lends follows the style, and a form the
    /// weapon in hand no longer takes is dropped.
    pub(super) fn practice_after_build(&mut self, id: EntityId) {
        let Some(slot) = self.hub_slots.get_mut(&id) else {
            return;
        };
        let Some(practice) = slot.practice.as_mut() else {
            return;
        };
        if practice.form && form_of(&self.cfg.looks, &practice.hands[RIGHT]).is_none() {
            practice.form = false;
        }
        let state = self.practice_state(id);
        if let Some(s) = self.sessions.get(&id) {
            s.send_control(FromZone::Practice(Ok(state)));
        }
    }

    /// Once a tick: the practice of a body that is dead, on its way to another zone or
    /// outside every practice ground is over.
    pub(super) fn practice_bounds(&mut self) {
        let over: Vec<EntityId> = self
            .hub_slots
            .iter()
            .filter(|(_, slot)| slot.practising())
            .filter(|(id, _)| {
                !self.zone.player(**id).is_some_and(|p| {
                    p.alive && !p.ghost && self.in_practice_ground(p.mover.mv.origin)
                })
            })
            .map(|(id, _)| *id)
            .collect();
        for id in over {
            self.practise(id, None);
        }
    }

    /// Shot is free in practice: the reserve behind each firearm (and each bow that
    /// draws on a stack) a practising body holds is the stack's cap, whatever it carries.
    /// After every count of the stacks (`restock`) and every reload.
    pub(super) fn practice_reserve(&mut self, id: EntityId) {
        if !self.hub_slots.get(&id).is_some_and(|s| s.practising()) {
            return;
        }
        let looks = &self.cfg.looks;
        let Some(p) = self.zone.player_mut(id) else {
            return;
        };
        let kit = &p.sheet.kit;
        for (g, hand) in p.mover.guns.iter_mut().zip([kit.primary, kit.secondary]) {
            let Some(ammo) = hand.and_then(|i| kit.abilities[i as usize].ammo_stack()) else {
                continue;
            };
            g.reserve = template(looks, ammo)
                .map(|t| t.cap.min(u16::MAX as u32) as u16)
                .filter(|cap| *cap > 0)
                .unwrap_or(RESERVE);
        }
    }

    /// Before the director judges the tick (`direct`): what a practising body did to a
    /// trial's fight this tick marks it (the module's words say what counts).
    pub(super) fn practice_marks(&mut self, events: &[ZoneEvent]) {
        let marks = &self.practised;
        if marks.live.is_empty()
            && marks.boons.is_empty()
            && !self.hub_slots.values().any(|s| s.practising())
        {
            return;
        }
        // A status that has run out, or was washed off, marks nothing any more.
        let zone = &self.zone;
        self.practised.boons.retain(|(carrier, source, status)| {
            zone.player(*carrier).is_some_and(|p| {
                let mut carried = p.mover.statuses.active();
                carried.any(|s| s.status == Some(*status) && s.source == *source)
            })
        });
        let mut marks: Vec<(String, EntityId)> = Vec::new();
        for ev in events {
            match *ev {
                ZoneEvent::ProjectileSpawned { id, owner, .. }
                | ZoneEvent::AreaSpawned { id, owner }
                    if self.practises(owner, false) =>
                {
                    self.practised.live.push((id, owner));
                }
                ZoneEvent::Hit {
                    attacker,
                    target,
                    kind,
                    ..
                } => {
                    let thrown = kind != HitKind::Melee;
                    marks.extend(self.mark_between(attacker, thrown, target));
                    marks.extend(self.mark_between(target, false, attacker));
                }
                ZoneEvent::StatusApplied {
                    target,
                    status,
                    source,
                    ..
                } => {
                    marks.extend(self.mark_between(source, true, target));
                    marks.extend(self.mark_between(target, false, source));
                    // On somebody else who is no creature: a fight it is in is marked
                    // now, and one it goes into while it carries the status will be.
                    if source != target
                        && self.practises(source, true)
                        && self.director.encounter_of(target).is_none()
                    {
                        marks.extend(self.marks_for(target, source));
                        self.practised.boons.push((target, source, status));
                    }
                }
                ZoneEvent::Healed { target, source, .. } if self.practises(source, true) => {
                    marks.extend(self.marks_for(target, source));
                }
                _ => {}
            }
        }
        for ev in events {
            if let ZoneEvent::ProjectileRemoved(id) | ZoneEvent::AreaRemoved(id) = *ev {
                self.practised.live.retain(|(live, _)| *live != id);
            }
        }
        for (encounter, human) in marks {
            if self.practised.marked(&encounter).is_none() {
                info!(body = human, encounter = %encounter, "a practising body in a trial's fight");
                self.director.spoil(&encounter);
                self.practised.fights.push((encounter, human));
            }
        }
    }

    /// Whether `id` practises in its own right (START.md 5, "Toma's questions": a question
    /// asks the body's own state at the moment of the deed): in the state, or, for what is
    /// not a blow of the hand, with a bolt or an area of its practice still there. A status
    /// somebody else's practice put on it does not count here, as it does for the marks.
    pub(super) fn practises_itself(&self, id: EntityId, thrown: bool) -> bool {
        self.hub_slots.get(&id).is_some_and(|s| s.practising())
            || (thrown && self.practised.live.iter().any(|(_, owner)| *owner == id))
    }

    /// Whether `id` counts as practising for the marks: in the state, carrying a status
    /// a practising body put on it, or (`thrown`: for what is not a blow of the hand)
    /// with a bolt or an area of its practice still there.
    fn practises(&self, id: EntityId, thrown: bool) -> bool {
        let marks = &self.practised;
        self.hub_slots.get(&id).is_some_and(|s| s.practising())
            || marks.boons.iter().any(|(carrier, _, _)| *carrier == id)
            || (thrown && marks.live.iter().any(|(_, owner)| *owner == id))
    }

    /// The marks, in `by`'s name, of every fight with a trial that `helped` is in.
    fn marks_for(&self, helped: EntityId, by: EntityId) -> Vec<(String, EntityId)> {
        self.director
            .fights_of(helped)
            .filter(|e| self.has_trial(e))
            .map(|e| (e.to_string(), by))
            .collect()
    }

    /// The mark of `human`'s dealing with `other`, when `human` practises and `other` is
    /// a creature of an encounter with a trial.
    fn mark_between(
        &self,
        human: EntityId,
        thrown: bool,
        other: EntityId,
    ) -> Option<(String, EntityId)> {
        if !self.practises(human, thrown) {
            return None;
        }
        let encounter = self.director.encounter_of(other)?;
        self.has_trial(encounter)
            .then(|| (encounter.to_string(), human))
    }

    /// Whether a trial of this map is judged at the clearing of the encounter `post`.
    fn has_trial(&self, post: &str) -> bool {
        let base = encounter_base(post);
        self.pack
            .trials
            .iter()
            .any(|t| t.map == self.world.name && t.encounter == base)
    }
}

/// `known` with the rounds in every firearm the body has in a hand now, by ability.
fn rounds_noted(mut known: Vec<(u16, u8)>, p: &gm_core::sim::Player) -> Vec<(u16, u8)> {
    let kit = &p.sheet.kit;
    for (g, hand) in p.mover.guns.iter().zip([kit.primary, kit.secondary]) {
        let Some(a) = hand.map(|i| &kit.abilities[i as usize]) else {
            continue;
        };
        if a.firearm.is_none() {
            continue;
        }
        match known.iter_mut().find(|(id, _)| *id == a.id.0) {
            Some(had) => had.1 = g.magazine,
            None => known.push((a.id.0, g.magazine)),
        }
    }
    known
}

/// Every firearm the body has in a hand holds what `rounds` says it held, and one it
/// says nothing of is loaded as a gun is issued: no reload under way, no shot lost or
/// won in between.
fn rounds_kept(rounds: &[(u16, u8)], p: &mut gm_core::sim::Player) {
    let kit = &p.sheet.kit;
    for (g, hand) in p.mover.guns.iter_mut().zip([kit.primary, kit.secondary]) {
        let Some(a) = hand.map(|i| &kit.abilities[i as usize]) else {
            continue;
        };
        let Some(f) = &a.firearm else {
            continue;
        };
        let held = rounds.iter().find(|(id, _)| *id == a.id.0);
        g.magazine = held.map_or(f.magazine, |(_, had)| (*had).min(f.magazine));
        g.reload_until = None;
        g.spray = 0;
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use gm_core::build::locked;
    use gm_core::vocab::Mode;
    use gm_hub_proto::protocol::StackReading;
    use gm_net::transport::{Identity, server_config};

    const ROOM: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../assets/maps/built/test_room.bsp"
    );
    const CONTENT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
    /// The post of the trial `yard` the test's zone has.
    const POST: &str = "yard#2";

    /// A wild zone of the test room under the town's name, with the shipped content, no
    /// hub behind it and nobody connected: a rack at its first spawn, a sparring master
    /// of the trial `yard` and an altar beside it, and (`ground`) all of it a practice ground. In it a
    /// body of `body` in `mode` with a hub's slot that wears `weapon`, the ladder's cells
    /// unearned, 29 balls carried.
    pub(in crate::zone) fn a_yard(
        ground: bool,
        body: &str,
        mode: Mode,
        weapon: &str,
    ) -> (Run, EntityId) {
        a_yard_at(TickRate::COMBAT, ground, body, mode, weapon)
    }

    /// [`a_yard`], ticking at `rate` (a town's 20 a second, or a fight's 64).
    pub(in crate::zone) fn a_yard_at(
        rate: TickRate,
        ground: bool,
        body: &str,
        mode: Mode,
        weapon: &str,
    ) -> (Run, EntityId) {
        let mut world = ZoneWorld::load(std::path::Path::new(ROOM)).expect("the test room");
        let spawn = world.spawns[0];
        world.name = "town".into();
        world.racks = vec![gm_bsp::Rack {
            origin: spawn.origin,
            family: String::new(),
        }];
        world.altars = vec![spawn.origin];
        world.areas = vec![gm_bsp::Area {
            key: "yard".into(),
            practice: ground,
            friendly: false,
            min: spawn.origin - Vec3::splat(4096.0),
            max: spawn.origin + Vec3::splat(4096.0),
        }];
        world.creature_posts = vec![gm_bsp::CreaturePost {
            creature: "yard_master".into(),
            encounter: POST.into(),
            origin: spawn.origin + Vec3::X * 250.0,
            yaw: 0.0,
        }];
        let identity = Identity::generate(&["localhost"]).unwrap();
        let endpoint = quinn::Endpoint::server(
            server_config(&identity).unwrap(),
            "127.0.0.1:0".parse().unwrap(),
        )
        .unwrap();
        let content = std::path::Path::new(CONTENT);
        let cfg = ZoneConfig {
            rate,
            wild: true,
            content: gm_content::load_dir(content, rate).expect("content"),
            looks: gm_content::looks::Looks::load_dir(content).expect("looks"),
            ..ZoneConfig::default()
        };
        let mut run = Run::start(cfg, Arc::new(world), endpoint, None);
        let def = run.pack.bodies.iter().find(|b| b.key == body).unwrap();
        let choice = control::BodyChoice {
            body: body.into(),
            mode,
            attributes: def.suggested,
            aspects: gm_core::matrix::Aspects::NONE,
            actives: Vec::new(),
        };
        let build = choice.build(&run.pack).unwrap();
        let id = run.zone.add_player_at(build, 1, spawn.origin, spawn.yaw);
        let mut worn: [String; PLACES] = Default::default();
        worn[RIGHT] = weapon.into();
        run.hub_slots.insert(
            id,
            HubSlot {
                arrival_reported: false,
                rite_card: None,
                character: 7,
                joined: Instant::now(),
                play_seconds_before: 0,
                last_save: Instant::now(),
                ghost_since: None,
                claimed_elsewhere: false,
                gear_seq: 10,
                build_seq: 0,
                worn: worn.clone(),
                stacks: vec![StackReading {
                    item: 1,
                    template: "ball".into(),
                    quantity: 29,
                    heals: None,
                }],
                bar: vec![None; 4],
                essence: None,
                locked: locked::SECOND | locked::SPELL,
                journey: Default::default(),
                rounds: Vec::new(),
                practice: None,
                answering: Vec::new(),
                skill_judged: None,
                look: Look::NONE,
            },
        );
        run.refit(id, &worn);
        run.restock(id);
        (run, id)
    }

    fn take(weapon: &str, off: &str) -> PracticeAsk {
        PracticeAsk::Take {
            weapon: weapon.into(),
            off: off.into(),
        }
    }

    /// What the body's kit has in the right hand and keeps shut.
    fn kit(run: &Run, id: EntityId) -> (Option<u16>, u8) {
        let worn = &run.zone.player(id).unwrap().worn;
        (worn.primary, worn.locked)
    }

    /// Dying and travelling end the practice as leaving the ground does: the look once
    /// a tick finds a body that is down, or a ghost, and puts its own things back.
    #[tokio::test]
    async fn dying_and_travelling_end_the_practice() {
        let (mut run, id) = a_yard(true, "huntress", Mode::Action, "bow");
        let own = kit(&run, id);
        assert_eq!(own, (run.pack.find("bow"), locked::SECOND | locked::SPELL));
        let greatsword = (run.pack.find("greatsword"), 0);

        assert_eq!(run.practice_ask(id, take("greatsword", "")), Ok(()));
        run.practice_bounds();
        assert_eq!(
            kit(&run, id),
            greatsword,
            "alive, in person, inside: it stands"
        );
        run.zone.player_mut(id).unwrap().alive = false;
        run.practice_bounds();
        assert!(!run.hub_slots[&id].practising());
        assert_eq!(kit(&run, id), own);
        // (Nothing begins for the dead.)
        assert_eq!(
            run.practice_ask(id, PracticeAsk::Begin),
            Err(w(W::SaidNotNowText).to_string())
        );

        run.zone.player_mut(id).unwrap().alive = true;
        assert_eq!(run.practice_ask(id, take("greatsword", "")), Ok(()));
        assert_eq!(kit(&run, id), greatsword);
        run.zone.set_ghost(id, true);
        run.practice_bounds();
        assert!(!run.hub_slots[&id].practising());
        assert_eq!(kit(&run, id), own);
    }

    /// A map without a practice ground (the dungeon) has no practice, in words.
    #[tokio::test]
    async fn there_is_no_practice_where_the_map_has_no_ground() {
        let (mut run, id) = a_yard(false, "huntress", Mode::Action, "bow");
        for ask in [
            PracticeAsk::Begin,
            take("greatsword", ""),
            PracticeAsk::Form(true),
        ] {
            assert_eq!(
                run.practice_ask(id, ask),
                Err(w(W::SaidPracticeNoneHereText).to_string())
            );
        }
        assert!(!run.hub_slots[&id].practising());
    }

    /// A look at the rack begins nothing and tells everything that hangs there, each thing
    /// with why the hands cannot take it and with what the kit is once it is taken.
    #[tokio::test]
    async fn a_look_tells_what_each_thing_would_bring() {
        let find = |run: &Run, shelf: &[RackThing], key: &str| {
            let at = shelf.iter().find(|t| t.template == key);
            let thing = at.unwrap_or_else(|| panic!("no {key} on the rack")).clone();
            assert!(run.hub_slots.values().all(|s| !s.practising()));
            thing
        };
        // A sword and nothing in the left hand: every weapon but the guns, and every piece.
        let (mut run, id) = a_yard(true, "soldier", Mode::Action, "sword");
        let shelf = run.shelf(id).expect("a rack");
        let lends = run.rack_lends(id).expect("a rack");
        let taken: Vec<&String> = (shelf.iter().filter(|t| t.no.is_none()))
            .map(|t| &t.template)
            .collect();
        assert_eq!(
            taken,
            lends.iter().collect::<Vec<_>>(),
            "in the zone's order"
        );
        assert_eq!(
            find(&run, &shelf, "musket").no,
            Some(RackNo::Style),
            "no gun out of First Person"
        );
        assert!(shelf.iter().all(|t| t.template != "cuirass"));
        // What it says a thing brings is what the kit then is.
        for thing in shelf.iter().filter(|t| t.no.is_none()) {
            let (weapon, off) = match thing.left {
                true => ("", thing.template.as_str()),
                false => (thing.template.as_str(), ""),
            };
            let own = run.zone.player(id).unwrap().worn.clone();
            assert_eq!(run.practice_ask(id, take(weapon, off)), Ok(()), "{thing:?}");
            let form = run.practice_ask(id, PracticeAsk::Form(true));
            let p = run.zone.player(id).unwrap();
            let (worn, brings) = (&p.worn, &thing.brings);
            if thing.left {
                assert_eq!((brings.guard, brings.attack), (worn.guard, None));
                assert!(brings.second.is_none_or(|i| Some(i) == worn.secondary));
            } else {
                assert_eq!(brings.attack, worn.primary, "{thing:?}");
                assert_eq!(brings.skill, worn.spell, "{thing:?}");
                assert_eq!(brings.signature, worn.signature, "{thing:?}");
                assert_eq!(brings.signature.is_some(), form.is_ok(), "{thing:?}");
                let second = worn.secondary.unwrap_or(p.sheet.build.secondary);
                assert_eq!(brings.second, Some(second), "{thing:?}");
            }
            run.practise(id, None);
            assert_eq!(run.zone.player(id).unwrap().worn, own);
        }

        // Both hands full: a piece for the left says so.
        let (run, id) = a_yard(true, "brute", Mode::Action, "greataxe");
        let shelf = run.shelf(id).expect("a rack");
        assert_eq!(find(&run, &shelf, "shield").no, Some(RackNo::BothHands));
        // First Person: what shoots, and why not the rest, which brings nothing.
        let (run, id) = a_yard(true, "soldier", Mode::Fps, "musket");
        let shelf = run.shelf(id).expect("a rack");
        for (key, no) in [
            ("musket", None),
            ("bow", None),
            ("sword", Some(RackNo::Style)),
            ("shield", Some(RackNo::Style)),
        ] {
            let thing = find(&run, &shelf, key);
            assert_eq!(thing.no, no, "{key}");
            assert_eq!(thing.brings == Brings::default(), no.is_some(), "{key}");
        }
    }

    /// A weapon of the rack has no make: the gear term's edge, its status on a blow and
    /// its frame's stamina are nought while it is held, what the armour takes off
    /// stands, a reading that comes meanwhile is kept, and the end puts the hub's term
    /// back whole.
    #[tokio::test]
    async fn a_weapon_of_the_rack_has_no_make() {
        let (mut run, id) = a_yard(true, "huntress", Mode::Action, "bow");
        let made = Gear {
            dealt: [120; 9],
            taken: [40; 9],
            on_hit: Some(gm_core::matrix::OnHit {
                status: gm_core::vocab::Status::Burn,
                chance: 20,
                duration_ms: 3000,
                magnitude_pm: 500,
            }),
            status_dealt: [130; 6],
            stamina_blows: 80,
            stamina_block: 70,
            ..Gear::NONE
        };
        run.zone.set_gear(id, made);
        let made = run.zone.player(id).unwrap().gear;

        // The locks lifted and nothing lent: the own bow keeps its make.
        assert_eq!(run.practice_ask(id, PracticeAsk::Begin), Ok(()));
        assert_eq!(run.zone.player(id).unwrap().gear, made);
        // A weapon of the rack.
        assert_eq!(run.practice_ask(id, take("greatsword", "")), Ok(()));
        let played = run.zone.player(id).unwrap().gear;
        assert_eq!((played.dealt, played.on_hit), ([0; 9], None));
        assert_eq!((played.status_dealt, played.stamina_blows), ([100; 6], 100));
        assert_eq!((played.taken, played.stamina_block), (made.taken, 70));
        assert_eq!(run.zone.player(id).unwrap().worn.stamina_blows, 100);
        // And a piece of the rack in the left hand.
        assert_eq!(run.practice_ask(id, take("sword", "shield")), Ok(()));
        assert_eq!(run.zone.player(id).unwrap().gear.stamina_block, 100);

        // A reading of the hub meanwhile (she wears a better bow now): the rack's sword
        // stays in the hand, without a make; the reading is kept.
        let mut better = made;
        better.dealt = [200; 9];
        let mut reading = GearReading {
            seq: 11,
            gear: better,
            templates: Default::default(),
            stacks: Vec::new(),
            bar: vec![None; 4],
            essence: None,
            locked: locked::SPELL,
            journey: Default::default(),
            build_seq: 0,
        };
        reading.templates[RIGHT] = "bow".into();
        run.take_reading(id, 7, &reading);
        let p = run.zone.player(id).unwrap();
        assert_eq!((p.gear.dealt, p.worn.locked), ([0; 9], 0));
        assert_eq!(p.worn.primary, run.pack.find("sword"));
        assert_eq!(run.hub_slots[&id].hub_gear(p.gear), better);

        run.practise(id, None);
        let p = run.zone.player(id).unwrap();
        assert_eq!(p.gear, better);
        assert_eq!(
            (p.worn.primary, p.worn.locked),
            (run.pack.find("bow"), locked::SPELL)
        );
    }

    /// The marks of the rule that a practising body passes no trial: a blow at a
    /// trial's creature, a blow from one, and a bolt loosed while practising that lands
    /// after the practice is over. A blow of the hand after the end marks nothing, and
    /// the marks go with the fight.
    #[tokio::test]
    async fn what_a_practising_body_does_to_a_trial_s_fight_marks_it() {
        let (mut run, id) = a_yard(true, "huntress", Mode::Action, "bow");
        let (master, _) = run.director.creatures_of(&run.zone, POST)[0];
        assert_eq!(run.director.encounter_of(master), Some(POST));
        let hit = |attacker, target, kind| ZoneEvent::Hit {
            attacker,
            target,
            amount: 5,
            kind,
            absorbed: 0,
            at: Vec3::ZERO,
            matchup: None,
            ability: 0,
        };
        let over =
            |run: &mut Run| run.directed_encounter(POST.into(), EncounterState::Reset, vec![]);

        // Not practising: nothing marks.
        run.practice_marks(&[
            hit(id, master, HitKind::Melee),
            hit(master, id, HitKind::Melee),
        ]);
        assert!(run.practised.marked(POST).is_none());

        // Practising: its blow marks; so does the master's on it.
        assert_eq!(run.practice_ask(id, PracticeAsk::Begin), Ok(()));
        run.practice_marks(&[hit(id, master, HitKind::Projectile)]);
        assert!(run.practised.marked(POST).is_some());
        over(&mut run);
        assert!(
            run.practised.marked(POST).is_none(),
            "the mark goes with the fight"
        );
        run.practice_marks(&[hit(master, id, HitKind::Melee)]);
        assert!(run.practised.marked(POST).is_some());
        over(&mut run);
        // A status it puts on the master, with no blow.
        run.practice_marks(&[ZoneEvent::StatusApplied {
            target: master,
            status: gm_core::vocab::Status::Slow,
            source: id,
            fresh: true,
        }]);
        assert!(run.practised.marked(POST).is_some());
        over(&mut run);

        // A bolt loosed while practising, the practice ended, and the bolt lands.
        run.practice_marks(&[ZoneEvent::AreaSpawned {
            id: 9000,
            owner: id,
        }]);
        run.practise(id, None);
        assert!(!run.hub_slots[&id].practising());
        run.practice_marks(&[hit(id, master, HitKind::Melee)]);
        assert!(
            run.practised.marked(POST).is_none(),
            "its own hand, after the end"
        );
        run.practice_marks(&[hit(id, master, HitKind::Area), ZoneEvent::AreaRemoved(9000)]);
        assert!(run.practised.marked(POST).is_some());
        over(&mut run);
        // With that gone, nothing of the practice is left to mark with.
        run.practice_marks(&[hit(id, master, HitKind::Projectile)]);
        assert!(run.practised.marked(POST).is_none());
        run.practise(id, None);

        // Somebody else's fight. A second body fights the master with its own hand; the
        // first, practising, puts a boon on it: the fight is nobody's pass.
        let spawn = run.world.spawns[0];
        let build = run.zone.player(id).unwrap().sheet.build.clone();
        let other = run
            .zone
            .add_player_at(build, 1, spawn.origin + Vec3::Y * 64.0, 0.0);
        let boon = |run: &mut Run, status| {
            use gm_core::vocab::{ApplyStatus, StackRule, StatusTarget};
            let now = run.zone.player(other).unwrap().last_input_tick;
            let verb = ApplyStatus {
                status,
                duration: 640,
                magnitude: 0.2,
                max_stacks: 1,
                stacking: StackRule::Refresh,
                target: StatusTarget::Allies,
                dispellable: true,
            };
            let carried = &mut run.zone.player_mut(other).unwrap().mover.statuses;
            carried.apply(&verb, 640, now, id, 1.0 / 64.0);
            run.practice_marks(&[ZoneEvent::StatusApplied {
                target: other,
                status,
                source: id,
                fresh: true,
            }]);
        };
        assert_eq!(run.practice_ask(id, PracticeAsk::Begin), Ok(()));
        boon(&mut run, gm_core::vocab::Status::Haste);
        assert!(run.practised.marked(POST).is_none(), "it fights nobody yet");
        // It goes into the fight carrying the boon, the practice of the first long over.
        run.practise(id, None);
        run.practice_marks(&[hit(other, master, HitKind::Melee)]);
        assert_eq!(run.practised.marked(POST), Some(other));
        over(&mut run);
        // The boon washed off: its own hand again, and its fight its own.
        run.zone.player_mut(other).unwrap().mover.statuses.clear();
        run.practice_marks(&[hit(other, master, HitKind::Melee)]);
        assert!(run.practised.marked(POST).is_none());
    }

    /// The own gun holds at the end what it held at the beginning, also where the end
    /// rearms nothing (a body with every cell earned and nothing lent), and the reserve
    /// is the stack's cap only while the practice lasts.
    #[tokio::test]
    async fn the_own_gun_holds_at_the_end_what_it_held_at_the_beginning() {
        let (mut run, id) = a_yard(true, "soldier", Mode::Fps, "musket");
        run.hub_slots.get_mut(&id).unwrap().locked = 0;
        run.refit(id, &run.hub_slots[&id].worn.clone());
        let gun = |run: &Run| {
            let g = run.zone.player(id).unwrap().mover.guns[0];
            (g.magazine, g.reserve)
        };
        assert_eq!(
            run.zone.player(id).unwrap().worn.primary,
            run.pack.find("musket")
        );
        assert_eq!(gun(&run), (1, 29));
        run.zone.player_mut(id).unwrap().mover.guns[0].magazine = 0;

        assert_eq!(run.practice_ask(id, PracticeAsk::Begin), Ok(()));
        assert_eq!(gun(&run), (0, 30), "the stack's cap behind it");
        // A load in the practice ground: the simulation took a ball of the reserve.
        let g = &mut run.zone.player_mut(id).unwrap().mover.guns[0];
        (g.magazine, g.reserve) = (1, 29);
        run.happened_rounds_loaded(id, 0, 1);
        assert_eq!(gun(&run), (1, 30));

        run.practise(id, None);
        assert_eq!(gun(&run), (0, 29));
        assert_eq!(run.hub_slots[&id].stacks[0].quantity, 29);
    }
}
