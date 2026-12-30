//! Brother Toma's questions in the zone (START.md 5, "Toma's questions, the contract", "What an
//! answer is"; CONTENT.md 3.5; TB-220): the deed that answers one is seen here and reported to
//! the hub as a pass of the question's act (`report_pass`, no card), which the hub writes as it
//! writes any trial's. An answer is always the asked cell's own ability, used by the character's
//! own body; what "used" asks is said cell by cell:
//!
//! - **The Second move, the Weapon skill, the Signature** (and any cell no line below names):
//!   an ability that deals damage of its own ([`deals_damage`], read from its row) answers when
//!   a blow the zone knows as its own (`ZoneEvent::Hit`, by the ability it names) lands on a
//!   creature; every other ability answers when it has been carried through
//!   (`ZoneEvent::Carried`: its script's last step resolved).
//! - **The Attack** answers when a blow of it, or of a later stage of its chain, hits a creature
//!   (with `against`: of that trial's kind), whatever his guard took of it.
//! - **The Guard** answers when the character parries a creature's blow (`Parried`) or holds its
//!   guard against one so that the guard takes some of it (`Hit` with `absorbed`), unless that
//!   blow broke the guard (`GuardBroken`).
//! - **The Body skill** answers at its start: when its script runs on the character's body while
//!   a Sparring Master has the character as his pupil (`Director::master_of`), read before the
//!   director takes the step, as the master himself reads it for his round ([`Run::skills_begun`]).
//!
//! With `against`, the creature is one of that trial's kind (its `creature`: the man in the
//! practice ground too). A question is asked only on its own map, once its opening trial has
//! passed, of a body with a hub slot (a character's own), not practising itself, and never again
//! once answered or while its answer is on its way. A companion's deed is its own body's: nothing
//! of it reaches here as its commander's.

use gm_core::build::Sheet;
use gm_core::trial::{Cell, QuestDef};
use gm_core::vocab::{Ability, AreaEffect, Trigger, Verb};

use super::*;

/// The abilities that sit in `cell` in a body's own hands now (`AbilityId`s), as its kit has
/// them: the Attack and the Second move with their chains' further stages, the Guard, the
/// body's own skill, the weapon's skill and the Signature where the ladder has opened them.
/// Empty: the cell holds nothing in these hands, and nothing answers its question.
pub(super) fn cell_abilities(pack: &ContentPack, sheet: &Sheet, cell: Cell) -> Vec<u16> {
    let kit = &sheet.kit;
    let id = |i: u8| kit.abilities.get(i as usize).map(|a| a.id.0);
    let with_chain = |start: Option<u8>| {
        let mut out = Vec::new();
        let mut at = start;
        while let Some(i) = at {
            match id(i) {
                Some(a) if !out.contains(&a) => out.push(a),
                _ => break,
            }
            at = kit.chain_next.get(i as usize).copied().flatten();
        }
        out
    };
    // (Of the pack's, one the kit has: a cell the ladder has not opened is not in it.)
    let in_kit = |index: Option<u16>| -> Vec<u16> {
        let held = index
            .and_then(|i| pack.abilities.get(i as usize))
            .map(|d| d.ability.id.0)
            .filter(|a| kit.abilities.iter().any(|k| k.id.0 == *a));
        held.into_iter().collect()
    };
    match cell {
        Cell::Attack => with_chain(kit.primary),
        Cell::Second => with_chain(kit.secondary),
        Cell::Guard => kit.guard.and_then(id).into_iter().collect(),
        Cell::Skill => in_kit(sheet.build.body_skill(pack)),
        Cell::Spell => in_kit(sheet.worn.spell),
        Cell::Signature => in_kit(sheet.worn.signature),
    }
}

/// Whether an ability deals damage of its own, read from its row: one of its own steps holds
/// damage over nothing (a blow, a bolt, an area, or the area its bolt bursts into, whose blows
/// name the bolt). What a status does later is not its own. Every other ability (it mends,
/// hides, quickens, stands a banner, lays a cloud, roars a foe weak, strips an effect) answers
/// by being carried through.
pub(super) fn deals_damage(ability: &Ability) -> bool {
    let area = |ae: &AreaEffect| ae.damage.is_some_and(|d| d.amount > 0);
    let bursts = |t: &[Trigger]| t.iter().any(|t| matches!(t, Trigger::Area(ae) if area(ae)));
    ability.steps.iter().any(|s| match &s.verb {
        Verb::MeleeArc(arc) => arc.damage.amount > 0,
        Verb::Projectile(p) => p.damage.amount > 0 || bursts(&p.on_hit) || bursts(&p.on_expire),
        Verb::AreaEffect(ae) => area(ae),
        Verb::ApplyStatus(_) | Verb::MoveSelf(_) | Verb::Guard(_) => false,
    })
}

/// How a deed told.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Told {
    /// A blow the zone knows as the ability's own landed on this creature.
    Struck { ability: u16, creature: EntityId },
    /// The ability's script was carried through.
    Carried { ability: u16 },
    /// The Guard turned this creature's blow.
    Turned { creature: EntityId },
    /// The Body skill was begun as this creature's pupil (`None`: no teacher's).
    Begun {
        ability: u16,
        master: Option<EntityId>,
    },
}

impl Run {
    /// Before the director takes the step's events: a script of a character's body skill
    /// that began since the last step, judged with whoever has the character as his pupil
    /// now, which is the moment the teacher himself reads it for his round (he yields in the
    /// director's step, and a blow that lands after it is no blow of his lesson). Each script
    /// is judged once, at the first step that sees it: a lesson begun while it runs does not
    /// make it a pupil's.
    pub(super) fn skills_begun(&mut self) {
        if !self.pack.quests.iter().any(|q| q.cell == Cell::Skill) {
            return;
        }
        let mut begun: Vec<(EntityId, u16)> = Vec::new();
        for (&body, slot) in self.hub_slots.iter_mut() {
            let Some(p) = self.zone.player(body) else {
                continue;
            };
            let Some(script) = p.mover.script else {
                continue;
            };
            let Some(ability) = p.sheet.kit.abilities.get(script.ability as usize) else {
                continue;
            };
            let ability = ability.id.0;
            let skill = cell_abilities(&self.pack, &p.sheet, Cell::Skill);
            if skill.contains(&ability) && slot.skill_judged != Some(script.started) {
                slot.skill_judged = Some(script.started);
                begun.push((body, ability));
            }
        }
        for (body, ability) in begun {
            let master = self.director.master_of(body);
            self.deed(body, Told::Begun { ability, master }, false);
        }
    }

    /// After the director has read the step's events: every event that may be a deed of a
    /// character's own body.
    pub(super) fn deeds(&mut self, events: &[ZoneEvent]) {
        if self.pack.quests.is_empty() {
            return;
        }
        // (A blow that broke the guard turned nothing, though its guard took some of it.)
        let broke: Vec<(EntityId, EntityId)> = events
            .iter()
            .filter_map(|e| match *e {
                ZoneEvent::GuardBroken { defender, attacker } => Some((defender, attacker)),
                _ => None,
            })
            .collect();
        for ev in events {
            match *ev {
                ZoneEvent::Hit {
                    attacker,
                    target,
                    absorbed,
                    ability,
                    kind,
                    ..
                } => {
                    // (A 0 is no ability's: a status's pulse, a riposte. It answers nothing.)
                    if ability != 0 && attacker != target {
                        let thrown = kind != HitKind::Melee;
                        let told = Told::Struck {
                            ability,
                            creature: target,
                        };
                        self.deed(attacker, told, thrown);
                    }
                    if absorbed > 0 && attacker != target && !broke.contains(&(target, attacker)) {
                        self.deed(target, Told::Turned { creature: attacker }, false);
                    }
                }
                ZoneEvent::Parried {
                    defender, attacker, ..
                } => self.deed(defender, Told::Turned { creature: attacker }, false),
                ZoneEvent::Carried { actor, ability } if ability != 0 => {
                    self.deed(actor, Told::Carried { ability }, false)
                }
                _ => {}
            }
        }
    }

    /// The creature's key, when `id` is a creature's body (a companion and a person are no
    /// creature of the deed's).
    fn creature_key(&self, id: EntityId) -> Option<&str> {
        match self.director.kind_of(id) {
            gm_ai::BodyKind::Creature { def } => {
                let def = self.pack.creatures.get(def as usize)?;
                (!def.npc).then_some(def.key.as_str())
            }
            _ => None,
        }
    }

    /// The creature of the trial a question is done against (`yard`: `yard_master`).
    fn against_creature(&self, q: &QuestDef) -> Option<&str> {
        (!q.against.is_empty())
            .then(|| self.pack.trials.iter().find(|t| t.key == q.against))
            .flatten()
            .map(|t| t.creature.as_str())
    }

    /// Whether `told` answers the question `q` of a body whose cell holds `cell` (with `sheet`).
    fn tells(&self, q: &QuestDef, told: Told, cell: &[u16], sheet: &Sheet) -> bool {
        let against = self.against_creature(q);
        let kind_ok = |creature: EntityId| {
            let key = self.creature_key(creature);
            key.is_some() && against.is_none_or(|a| key == Some(a))
        };
        let own = |a: u16| sheet.kit.abilities.iter().find(|k| k.id.0 == a);
        match (q.cell, told) {
            (Cell::Guard, Told::Turned { creature }) => !cell.is_empty() && kind_ok(creature),
            (Cell::Attack, Told::Struck { ability, creature }) => {
                cell.contains(&ability) && kind_ok(creature)
            }
            (Cell::Skill, Told::Begun { ability, master }) => {
                let pupil = match against {
                    Some(_) => master.is_some_and(kind_ok),
                    None => true,
                };
                cell.contains(&ability) && pupil
            }
            (Cell::Second | Cell::Spell | Cell::Signature, Told::Struck { ability, creature }) => {
                cell.contains(&ability)
                    && own(ability).is_some_and(deals_damage)
                    && kind_ok(creature)
            }
            (Cell::Second | Cell::Spell | Cell::Signature, Told::Carried { ability }) => {
                cell.contains(&ability) && own(ability).is_some_and(|a| !deals_damage(a))
            }
            _ => false,
        }
    }

    /// One deed of `body`'s: each question it answers is reported.
    fn deed(&mut self, body: EntityId, told: Told, thrown: bool) {
        let Some(slot) = self.hub_slots.get(&body) else {
            return;
        };
        if self.practises_itself(body, thrown) {
            return;
        }
        let Some(sheet) = self.zone.player(body).map(|p| p.sheet.clone()) else {
            return;
        };
        let map = self.world.name.as_str();
        let journey = &slot.journey;
        let open = |q: &&QuestDef| {
            q.map == map
                && !journey.has(&q.key)
                && !slot.answering.contains(&q.key)
                && (q.after.is_empty() || journey.has(&q.after))
        };
        let answered: Vec<String> = self
            .pack
            .quests
            .iter()
            .filter(open)
            .filter(|q| {
                let cell = cell_abilities(&self.pack, &sheet, q.cell);
                self.tells(q, told, &cell, &sheet)
            })
            .map(|q| q.key.clone())
            .collect();
        for key in answered {
            self.answer(body, key, told);
        }
    }

    /// A question answered by `body`: reported to the hub once, as a pass of its act. It is
    /// `answering` until the hub's answer comes (`question_answered`). (Without a hub nothing
    /// is written, as with any pass: a body has a slot only under a hub.)
    fn answer(&mut self, body: EntityId, key: String, told: Told) {
        let Some(slot) = self.hub_slots.get_mut(&body) else {
            return;
        };
        slot.answering.push(key.clone());
        info!(body, character = slot.character, question = %key, ?told, "a question answered");
        self.report.questions_answered += 1;
        self.report_pass(body, key, 0, None);
    }

    /// The hub's answer to a question's pass (`on_trial_answered`): on the books, the key is
    /// on the character's journey here and its client is told (the hub sends no reading for
    /// a pass that is no stage's); not, the next deed asks again.
    pub(super) fn question_answered(&mut self, body: Option<EntityId>, key: &str, on_books: bool) {
        let Some(body) = body else {
            return;
        };
        let Some(slot) = self.hub_slots.get_mut(&body) else {
            return;
        };
        slot.answering.retain(|k| k != key);
        if !on_books || slot.journey.has(key) {
            return;
        }
        slot.journey.passed.push(key.to_string());
        let journey = slot.journey.clone();
        self.director.set_passed(body, &journey.passed);
        if let Some(s) = self.sessions.get(&body) {
            s.send_control(FromZone::Journey(journey));
        }
    }

    /// Whether `key` is a question's.
    pub(super) fn is_question(&self, key: &str) -> bool {
        self.pack.quests.iter().any(|q| q.key == key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gm_core::vocab::Mode;
    use gm_hub_proto::protocol::{PLACES, StackReading};
    use gm_net::control::PracticeAsk;
    use gm_net::transport::{Identity, server_config};

    const ROOM: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../assets/maps/built/test_room.bsp"
    );
    const CONTENT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
    /// The post of the trial `yard` the test's zone has, and its training dummy's.
    const MASTERS: &str = "yard#2";
    const DUMMIES: &str = "range";

    /// A wild zone of the test room under the town's name, with the shipped content, no hub
    /// behind it and nobody connected: a Sparring Master of the trial `yard` and a training
    /// dummy, and (`ground`) all of it a practice ground. In it a character of `body` in
    /// `mode` holding `hands` (right, left), with a hub's slot, the ladder's cells unearned.
    fn a_yard(ground: bool, body: &str, mode: Mode, hands: [&str; 2]) -> (Run, EntityId) {
        let rate = TickRate::COMBAT;
        let mut world = ZoneWorld::load(std::path::Path::new(ROOM)).expect("the test room");
        let spawn = world.spawns[0];
        world.name = "town".into();
        world.areas = vec![gm_bsp::Area {
            key: "yard".into(),
            practice: ground,
            friendly: false,
            min: spawn.origin - Vec3::splat(4096.0),
            max: spawn.origin + Vec3::splat(4096.0),
        }];
        world.racks = vec![gm_bsp::Rack {
            origin: spawn.origin,
            family: String::new(),
        }];
        let post = |creature: &str, encounter: &str, x: f32| gm_bsp::CreaturePost {
            creature: creature.into(),
            encounter: encounter.into(),
            origin: spawn.origin + Vec3::X * x,
            yaw: 0.0,
        };
        world.creature_posts = vec![
            post("yard_master", MASTERS, 250.0),
            post("dummy", DUMMIES, -250.0),
        ];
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
        let id = a_character(&mut run, 7, body, mode, hands);
        (run, id)
    }

    /// A character of `body` beside the others, with a slot of its own.
    fn a_character(
        run: &mut Run,
        character: i64,
        body: &str,
        mode: Mode,
        hands: [&str; 2],
    ) -> EntityId {
        let spawn = run.world.spawns[0];
        let def = run.pack.bodies.iter().find(|b| b.key == body).unwrap();
        let choice = control::BodyChoice {
            body: body.into(),
            mode,
            attributes: def.suggested,
            aspects: def.element.map_or(
                gm_core::matrix::Aspects::NONE,
                gm_core::matrix::Aspects::one,
            ),
            actives: Vec::new(),
        };
        let build = choice.build(&run.pack).unwrap();
        let at = spawn.origin + Vec3::Y * 64.0 * character as f32;
        let id = run.zone.add_player_at(build, 1, at, spawn.yaw);
        let mut worn: [String; PLACES] = Default::default();
        (worn[0], worn[1]) = (hands[0].into(), hands[1].into());
        run.hub_slots.insert(id, a_slot(character, worn.clone()));
        run.refit(id, &worn);
        run.restock(id);
        id
    }

    /// A hub's slot of `character` wearing `worn`: the ladder's cells unearned, nothing passed.
    fn a_slot(character: i64, worn: [String; PLACES]) -> HubSlot {
        HubSlot {
            arrival_reported: false,
            rite_card: None,
            character,
            joined: Instant::now(),
            play_seconds_before: 0,
            last_save: Instant::now(),
            ghost_since: None,
            claimed_elsewhere: false,
            gear_seq: 10,
            build_seq: 0,
            worn,
            stacks: vec![StackReading {
                item: 1,
                template: "ball".into(),
                quantity: 29,
                heals: None,
            }],
            bar: vec![None; 4],
            essence: None,
            locked: gm_core::build::locked::SECOND | gm_core::build::locked::SPELL,
            journey: Default::default(),
            rounds: Vec::new(),
            practice: None,
            answering: Vec::new(),
            skill_judged: None,
            look: Look::NONE,
        }
    }

    /// The ladder's cells opened for `id`, and `passed` on its journey, as a reading would.
    fn has_passed(run: &mut Run, id: EntityId, passed: &[&str]) {
        let slot = run.hub_slots.get_mut(&id).unwrap();
        slot.locked = 0;
        slot.journey.passed = passed.iter().map(|p| p.to_string()).collect();
        let worn = slot.worn.clone();
        run.refit(id, &worn);
    }

    fn master(run: &Run) -> EntityId {
        run.director.creatures_of(&run.zone, MASTERS)[0].0
    }

    fn dummy(run: &Run) -> EntityId {
        run.director.creatures_of(&run.zone, DUMMIES)[0].0
    }

    fn cell(run: &Run, id: EntityId, cell: Cell) -> Vec<u16> {
        cell_abilities(&run.pack, &run.zone.player(id).unwrap().sheet, cell)
    }

    fn hit(attacker: EntityId, target: EntityId, ability: u16, absorbed: i32) -> ZoneEvent {
        ZoneEvent::Hit {
            attacker,
            target,
            amount: 5,
            kind: HitKind::Melee,
            absorbed,
            at: Vec3::ZERO,
            matchup: None,
            ability,
        }
    }

    fn answering(run: &Run, id: EntityId) -> Vec<&str> {
        run.hub_slots[&id]
            .answering
            .iter()
            .map(String::as_str)
            .collect()
    }

    const NONE: [&str; 0] = [];

    /// The script of the ability `ability` begun on `id`'s body now, as a press begins it.
    fn begin(run: &mut Run, id: EntityId, ability: u16) {
        let p = run.zone.player_mut(id).unwrap();
        let at = p.sheet.kit.abilities.iter().position(|a| a.id.0 == ability);
        let now = p.last_input_tick;
        p.mover.script = Some(gm_core::sim::Script {
            ability: at.expect("in the kit") as u8,
            started: now,
            next_step: 0,
            ends: now.wrapping_add(30),
            shot: 0,
            target: 0,
        });
    }

    /// The Second move (as the Weapon skill and the Signature): one that deals damage of its own
    /// (the soldier's shield bash) answers by a blow of its own on a creature, never by being
    /// carried through; one that deals none (the elder's mend, from the focus) answers when it
    /// has been carried through, whoever it reached.
    #[tokio::test]
    async fn a_second_move_answers_by_its_kind() {
        let (mut run, id) = a_yard(false, "soldier", Mode::Action, ["sword", "shield"]);
        has_passed(&mut run, id, &["arrival", "yard"]);
        let bash = cell(&run, id, Cell::Second)[0];
        let carried = |actor, ability| ZoneEvent::Carried { actor, ability };
        run.deeds(&[carried(id, bash)]);
        assert_eq!(answering(&run, id), NONE);
        run.deeds(&[hit(id, dummy(&run), bash, 0)]);
        assert_eq!(answering(&run, id), ["toma_second"]);

        let elder = a_character(&mut run, 8, "elder", Mode::Rpg, ["wand", "focus"]);
        has_passed(&mut run, elder, &["arrival", "yard"]);
        let mend = cell(&run, elder, Cell::Second)[0];
        let sheet = &run.zone.player(elder).unwrap().sheet;
        let row = sheet.kit.abilities.iter().find(|a| a.id.0 == mend).unwrap();
        assert!(!deals_damage(row), "the mend deals none of its own");
        run.deeds(&[hit(elder, dummy(&run), mend, 0)]);
        assert_eq!(answering(&run, elder), NONE);
        run.deeds(&[carried(elder, mend)]);
        assert_eq!(answering(&run, elder), ["toma_second"]);
    }

    /// The Attack answers when a blow of it, or of a later stage of its chain, lands on a
    /// Sparring Master, whatever his guard took of it; not on a training dummy. A blow no
    /// ability names (0: a pulse, a riposte) answers nothing.
    #[tokio::test]
    async fn the_attack_answers_on_a_master_and_not_on_a_dummy() {
        let (mut run, id) = a_yard(false, "soldier", Mode::Action, ["sword", "shield"]);
        let attack = cell(&run, id, Cell::Attack);
        assert!(attack.len() > 1, "the sword's chain: {attack:?}");
        let (master, dummy) = (master(&run), dummy(&run));
        run.deeds(&[hit(id, dummy, attack[0], 0)]);
        assert_eq!(answering(&run, id), NONE);
        run.deeds(&[hit(id, master, 0, 0)]);
        assert_eq!(answering(&run, id), NONE);
        // The chain's last blow, half of it on his guard.
        run.deeds(&[hit(id, master, attack[attack.len() - 1], 3)]);
        assert_eq!(answering(&run, id), ["toma_attack"]);
    }

    /// The Guard answers a blow of the master's it turned, held or parried; a blow he left, one
    /// that landed whole, one that broke the guard, and a turn by a body whose Guard is empty
    /// answer nothing.
    #[tokio::test]
    async fn the_guard_answers_a_blow_of_the_master_s_that_it_turned() {
        let (mut run, id) = a_yard(false, "soldier", Mode::Action, ["sword", "shield"]);
        let master = master(&run);
        assert!(!cell(&run, id, Cell::Guard).is_empty());
        run.deeds(&[ZoneEvent::Missed { attacker: master }]);
        run.deeds(&[hit(master, id, 0, 0)]);
        let broke = ZoneEvent::GuardBroken {
            defender: id,
            attacker: master,
        };
        run.deeds(&[hit(master, id, 0, 4), broke]);
        assert_eq!(answering(&run, id), NONE);
        run.deeds(&[hit(master, id, 0, 4)]);
        assert_eq!(answering(&run, id), ["toma_guard"]);
        let friend = a_character(&mut run, 8, "soldier", Mode::Action, ["sword", "shield"]);
        let parried = ZoneEvent::Parried {
            defender: friend,
            attacker: master,
            raw: 5,
        };
        run.deeds(&[parried]);
        assert_eq!(answering(&run, friend), ["toma_guard"]);
        // A First Person body holds no guard: nothing it is told of turns answers.
        let gun = a_character(&mut run, 9, "veteran", Mode::Fps, ["musket", ""]);
        assert!(cell(&run, gun, Cell::Guard).is_empty());
        run.deeds(&[hit(master, gun, 0, 4)]);
        assert_eq!(answering(&run, gun), NONE);
    }

    /// The Body skill answers at its start while a Sparring Master has the character as his
    /// pupil, for a skill that harms (the soldier's) and one that does not (the sorceress's
    /// haste) alike; not out of a lesson, not by where it lands or how it ends; and a body with
    /// no skill to use (a preset of no body) answers nothing.
    #[tokio::test]
    async fn the_body_skill_answers_at_its_start_as_a_master_s_pupil() {
        let (mut run, id) = a_yard(false, "soldier", Mode::Action, ["sword", "shield"]);
        let master = master(&run);
        let skill = cell(&run, id, Cell::Skill)[0];
        // Not his pupil: begun, landed on him, carried through, nothing.
        begin(&mut run, id, skill);
        run.skills_begun();
        run.deeds(&[
            hit(id, master, skill, 0),
            ZoneEvent::Carried {
                actor: id,
                ability: skill,
            },
        ]);
        assert_eq!(answering(&run, id), NONE);
        // The lesson begun while that script still runs (a blow of hers on him): the script
        // began out of it, and is judged once.
        let attack = cell(&run, id, Cell::Attack)[0];
        run.direct(&[hit(id, master, attack, 0)]);
        assert_eq!(run.director.master_of(id), Some(master));
        run.skills_begun();
        assert_eq!(answering(&run, id), NONE);
        // A script of it begun as his pupil: it answers.
        let p = run.zone.player_mut(id).unwrap();
        p.last_input_tick = p.last_input_tick.wrapping_add(40);
        begin(&mut run, id, skill);
        run.skills_begun();
        assert!(answering(&run, id).contains(&"toma_body"));

        // A skill that harms nobody alike: the sorceress's haste, in her own lesson.
        let (mut her_run, mage) = a_yard(false, "sorceress", Mode::Rpg, ["staff", ""]);
        let her_master = self::master(&her_run);
        let haste = cell(&her_run, mage, Cell::Skill)[0];
        let sheet = &her_run.zone.player(mage).unwrap().sheet;
        let row = sheet
            .kit
            .abilities
            .iter()
            .find(|a| a.id.0 == haste)
            .unwrap();
        assert!(!deals_damage(row), "the haste deals none of its own");
        let staff = cell(&her_run, mage, Cell::Attack)[0];
        her_run.direct(&[hit(mage, her_master, staff, 0)]);
        assert_eq!(her_run.director.master_of(mage), Some(her_master));
        begin(&mut her_run, mage, haste);
        her_run.skills_begun();
        assert!(answering(&her_run, mage).contains(&"toma_body"));
        // A build of no body (as a preset may be) has no skill to use: the cell is empty,
        // nothing answers.
        let mut preset = run.zone.player(id).unwrap().sheet.build.clone();
        preset.body = None;
        let spawn = run.world.spawns[0];
        let bare = run
            .zone
            .add_player_at(preset, 1, spawn.origin - Vec3::Y * 128.0, 0.0);
        run.hub_slots.insert(bare, a_slot(9, Default::default()));
        assert!(cell(&run, bare, Cell::Skill).is_empty());
        run.skills_begun();
        assert_eq!(answering(&run, bare), NONE);
    }

    /// Only the character's own body answers: a body that is no character's (a companion's,
    /// a mind's) answers nothing for anybody, and a friend's blow answers the friend's
    /// question and not the character's.
    #[tokio::test]
    async fn only_the_own_body_answers() {
        let (mut run, id) = a_yard(false, "soldier", Mode::Action, ["sword", "shield"]);
        let attack = cell(&run, id, Cell::Attack)[0];
        let master = master(&run);
        // A body a mind drives, as a companion's is, of her own sheet and side, with no hub
        // slot: its blow is its own, and nobody's answer.
        let sheet = run.zone.player(id).unwrap().sheet.clone();
        let spawn = run.world.spawns[0];
        let at = spawn.origin - Vec3::Y * 64.0;
        let companion = run
            .zone
            .add_body(sheet, at, 0.0, gm_core::sim::Driver::Mind);
        run.deeds(&[hit(companion, master, attack, 0)]);
        assert_eq!(answering(&run, id), NONE);
        assert_eq!(run.report.questions_answered, 0);
        let friend = a_character(&mut run, 8, "soldier", Mode::Action, ["sword", "shield"]);
        run.deeds(&[hit(friend, master, attack, 0)]);
        assert_eq!(answering(&run, friend), ["toma_attack"]);
        assert_eq!(answering(&run, id), NONE);
    }

    /// A practising body answers nothing, and a friend beside it, in the same fight, does:
    /// what is asked is the body's own state at the moment of the deed.
    #[tokio::test]
    async fn a_practising_body_answers_nothing_and_a_friend_beside_it_does() {
        let (mut run, id) = a_yard(true, "soldier", Mode::Action, ["sword", "shield"]);
        let friend = a_character(&mut run, 8, "soldier", Mode::Action, ["sword", "shield"]);
        let attack = cell(&run, id, Cell::Attack)[0];
        let master = master(&run);
        assert_eq!(run.practice_ask(id, PracticeAsk::Begin), Ok(()));
        run.deeds(&[hit(id, master, attack, 0), hit(friend, master, attack, 0)]);
        assert_eq!(answering(&run, id), NONE);
        assert_eq!(answering(&run, friend), ["toma_attack"]);
    }

    /// The zone judges the opening: the Second move answers once the Yard has passed, and
    /// on a training dummy too (no `against`).
    #[tokio::test]
    async fn the_second_move_waits_for_the_yard() {
        let (mut run, id) = a_yard(false, "soldier", Mode::Action, ["sword", "shield"]);
        has_passed(&mut run, id, &[]);
        let second = cell(&run, id, Cell::Second)[0];
        let dummy = dummy(&run);
        run.deeds(&[hit(id, dummy, second, 0)]);
        assert_eq!(answering(&run, id), NONE, "before the Yard");
        has_passed(&mut run, id, &["arrival", "yard"]);
        run.deeds(&[hit(id, dummy, second, 0)]);
        assert_eq!(answering(&run, id), ["toma_second"]);
    }

    /// An answer is reported once: not again while its answer is on its way, nor once it is
    /// on the books (the client is told then, by its journey); one the hub did not write is
    /// asked again at the next deed.
    #[tokio::test]
    async fn an_answer_is_reported_once() {
        let (mut run, id) = a_yard(false, "soldier", Mode::Action, ["sword", "shield"]);
        let attack = cell(&run, id, Cell::Attack)[0];
        let master = master(&run);
        for _ in 0..3 {
            run.deeds(&[hit(id, master, attack, 0)]);
        }
        assert_eq!(run.report.questions_answered, 1);
        run.question_answered(Some(id), "toma_attack", true);
        assert_eq!(answering(&run, id), NONE);
        assert!(run.hub_slots[&id].journey.has("toma_attack"));
        run.deeds(&[hit(id, master, attack, 0)]);
        assert_eq!(run.report.questions_answered, 1);
        // Not written: asked again.
        let friend = a_character(&mut run, 8, "soldier", Mode::Action, ["sword", "shield"]);
        run.deeds(&[hit(friend, master, attack, 0)]);
        run.question_answered(Some(friend), "toma_attack", false);
        assert!(!run.hub_slots[&friend].journey.has("toma_attack"));
        run.deeds(&[hit(friend, master, attack, 0)]);
        assert_eq!(run.report.questions_answered, 3);
    }

    /// A question of another map is not answered here (the Weapon skill's is the Dungeon's),
    /// and an empty cell is not answered by what sits in another (no Essence: no Signature).
    #[tokio::test]
    async fn another_map_s_question_and_an_empty_cell_answer_nothing() {
        let (mut run, id) = a_yard(false, "soldier", Mode::Action, ["sword", "shield"]);
        has_passed(&mut run, id, &["arrival", "yard", "gate", "rite"]);
        let dummy = dummy(&run);
        let spell = cell(&run, id, Cell::Spell);
        assert!(!spell.is_empty(), "the sword's skill, opened");
        run.deeds(&[hit(id, dummy, spell[0], 0)]);
        assert!(!answering(&run, id).contains(&"toma_weapon"));
        assert!(cell(&run, id, Cell::Signature).is_empty());
        for cell in [Cell::Attack, Cell::Second, Cell::Skill] {
            let a = self::cell(&run, id, cell)[0];
            run.deeds(&[
                hit(id, dummy, a, 0),
                ZoneEvent::Carried {
                    actor: id,
                    ability: a,
                },
            ]);
        }
        assert!(!answering(&run, id).contains(&"toma_signature"));
        // (What it did answer on the dummy: the Second move.)
        assert_eq!(answering(&run, id), ["toma_second"]);
    }
}
