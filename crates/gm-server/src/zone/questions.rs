//! The quests in the zone (START.md 5, "Toma's questions, the contract", "What an answer is",
//! "Any giver's quests"; CONTENT.md 3.5; TB-220, TB-306): the deed that answers one is seen here
//! and reported to the hub as a pass of the quest's act (`report_pass`, no card), which the hub
//! writes as it writes any trial's. Whoever gives it, a quest is judged by its kind of deed
//! ([`Run::tells`], an arm a kind); the rest (its map, its opening, once) is every quest's.
//!
//! **Speaking to people** (`Deed::Speak`, TB-307): `E` at a person reaches the zone as
//! `FromClient::Talk` ([`Run::on_talk`]: a living person of the pack within reach of the own
//! body, or nothing). Each person the quest names is a part, reported as a pass of the part's
//! own act (`QuestDef::part_key`) exactly as an answer is; with every part on the books,
//! speaking to the giver answers the quest. Parts count from the moment the quest is open,
//! whether or not its giver was heard.
//!
//! **Carrying a thing** (`Deed::Carry`, TB-308): the thing is a part, `<key>_taken`, taken
//! when its giver is spoken to ([`Run::takes`]: TB-309 adds a place); with it on the books,
//! speaking to the receiver answers the quest. Nothing is lost by dying or leaving: the part is
//! on the books.
//!
//! **Taking a thing at a place** (`Deed::Take`, TB-309): the place is the map's `gm_goal` of the
//! row's key; `E` there reaches the zone as `FromClient::Take` with the goal's number
//! ([`Run::on_take`]: by the shrine's rule of reach, else nothing), which takes the thing (the
//! part `<key>_taken`); with it on the books, speaking to the giver answers the quest.
//!
//! **The cell's deed** (`Deed::Cell`, brother Toma's six): an answer is the asked cell's own
//! ability, used by the character's own body; what "used" asks is said cell by cell:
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
//!   director takes the step and after it, as the master himself reads it ([`Run::skills_used`]).
//!
//! With `against`, the creature is one of that trial's kind (its `creature`: the man in the
//! practice ground too), and a body practising itself answers no cell. A quest is asked only on
//! its own map, once its opening trial has passed, of a body with a hub slot (a character's
//! own), and never again once answered or while its answer is on its way. A companion's deed is
//! its own body's: nothing of it reaches here as its commander's.

use gm_core::build::Sheet;
use gm_core::trial::{Cell, Deed, QuestDef, TAKEN};
use gm_core::vocab::{Ability, AreaEffect, Trigger, Verb};
use gm_net::control::Journey;

use super::press::Press;
use super::*;

/// The abilities that sit in `cell` in a body's own hands now: `Sheet::cell_abilities`, the
/// rule the client says an empty cell by too.
pub(super) fn cell_abilities(pack: &ContentPack, sheet: &Sheet, cell: Cell) -> Vec<u16> {
    sheet.cell_abilities(pack, cell)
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
    /// `E` at this person (a living person of the pack, in reach).
    Spoke { person: EntityId },
    /// `E` at this place, in reach: the map's `gm_goal` by its number (TB-309).
    Took { place: u8 },
}

/// How far from the own body the zone takes a `Talk` at a person: the client's reach, and a
/// little for the way the two see positions (the client draws the others a moment behind).
const TALK_REACH: f32 = NPC_REACH * 1.25;

impl Run {
    /// Before the director takes the step's events and again after it: a character's body
    /// skill whose script runs on its body in a step in which a Sparring Master has it as his
    /// pupil (START.md 5, "The Body skill is used as a Sparring Master's pupil"). That is what
    /// the master himself takes for "used" (`teachers_after` reads the same script after the
    /// same simulation): before, for the skill begun in his lesson (in his third round he
    /// yields in the director's step); after, for one whose own blow began the lesson in it.
    /// Judged in every such step until it answers; `answering` and the journey make it once.
    pub(super) fn skills_used(&mut self) {
        if !self
            .pack
            .quests
            .iter()
            .any(|q| q.cell() == Some(Cell::Skill))
        {
            return;
        }
        let used: Vec<(EntityId, u16)> = self
            .hub_slots
            .keys()
            .filter_map(|&body| {
                let p = self.zone.player(body)?;
                let script = p.mover.script?;
                let ability = p.sheet.kit.abilities.get(script.ability as usize)?.id.0;
                cell_abilities(&self.pack, &p.sheet, Cell::Skill)
                    .contains(&ability)
                    .then_some((body, ability))
            })
            .collect();
        for (body, ability) in used {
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

    /// The role of the person whose body `id` is (a creature of the pack with `npc` and a role).
    fn person_role(&self, id: EntityId) -> Option<&str> {
        match self.director.kind_of(id) {
            gm_ai::BodyKind::Creature { def } => {
                let def = self.pack.creatures.get(def as usize)?;
                (def.npc && !def.role.is_empty()).then_some(def.role.as_str())
            }
            _ => None,
        }
    }

    /// `ClientEvent::Talk`: `E` at the person `to` (TB-307). A deed when `to` is a living person
    /// of the pack within [`TALK_REACH`] of the own living body; anything else is dropped
    /// without a word (the client sends it for every person it speaks to).
    pub(super) fn on_talk(&mut self, id: EntityId, to: EntityId) {
        let (Some(me), Some(them)) = (self.zone.player(id), self.zone.player(to)) else {
            return;
        };
        let near = (them.mover.mv.origin - me.mover.mv.origin).length() <= TALK_REACH;
        if me.alive && !me.ghost && them.alive && near && self.person_role(to).is_some() {
            self.deed(id, Told::Spoke { person: to }, false);
        }
    }

    /// `ClientEvent::Take`: `E` at the map's `gm_goal` number `place` (TB-309), by the
    /// shrine's rule of reach; a press a few steps early waits for them (`press.rs`).
    pub(super) fn on_take(&mut self, id: EntityId, place: u8) {
        if !self.early(id, Press::Take(place)) {
            self.take_at(id, place);
        }
    }

    /// The press itself, where the body stands now: a deed in reach of the place, else
    /// dropped without a word (what is taken there is the quests' to say, `takes`).
    pub(super) fn take_at(&mut self, id: EntityId, place: u8) {
        if self.short_of(id, Press::Take(place)) == Some(0.0) {
            self.deed(id, Told::Took { place }, false);
        }
    }

    /// The creature of the trial a deed is done against (`yard`: `yard_master`; empty: none).
    fn against_creature(&self, against: &str) -> Option<&str> {
        (!against.is_empty())
            .then(|| self.pack.trials.iter().find(|t| t.key == against))
            .flatten()
            .map(|t| t.creature.as_str())
    }

    /// What `told` answers of the open quest `q` of a body with `sheet` (`practising` itself)
    /// whose journey is `journey` and whose reports on their way are `answering`: the quest's
    /// own key, a part's, or nothing. By its kind of deed, an arm a kind (a later kind is one
    /// arm here, and its fact a `Told` of its own).
    fn tells(
        &self,
        q: &QuestDef,
        told: Told,
        sheet: &Sheet,
        practising: bool,
        (journey, answering): (&Journey, &[String]),
    ) -> Option<String> {
        match &q.deed {
            Deed::Cell { cell, against } => {
                let held = cell_abilities(&self.pack, sheet, *cell);
                let tells = !practising && self.cell_tells(*cell, against, told, &held, sheet);
                tells.then(|| q.key.clone())
            }
            Deed::Speak { to } => {
                let Told::Spoke { person } = told else {
                    return None;
                };
                let role = self.person_role(person)?;
                if role == q.giver {
                    // Every part on the books, and the giver spoken to: the answer.
                    let all = to.iter().all(|r| journey.has(&q.part_key(r)));
                    all.then(|| q.key.clone())
                } else if to.iter().any(|r| r == role) {
                    let key = q.part_key(role);
                    (!journey.has(&key) && !answering.contains(&key)).then_some(key)
                } else {
                    None
                }
            }
            // (A thing carried goes to its receiver; a thing taken at a place goes back to the
            // giver, TB-309.)
            Deed::Carry { .. } | Deed::Take { .. } => {
                let taken = q.part_key(TAKEN);
                let has_it = journey.has(&taken);
                if !has_it && !answering.contains(&taken) && self.takes(q, told) {
                    Some(taken)
                } else {
                    (has_it && self.spoke_to(told, q.back_to())).then(|| q.key.clone())
                }
            }
        }
    }

    /// Whether `told` is `E` at a person of `role`.
    fn spoke_to(&self, told: Told, role: &str) -> bool {
        matches!(told, Told::Spoke { person } if self.person_role(person) == Some(role))
    }

    /// Whether `told` takes a quest's thing: a carry quest's from its giver, spoken to; a take
    /// quest's at its place of the land, the `gm_goal` of its key (TB-309).
    fn takes(&self, q: &QuestDef, told: Told) -> bool {
        match (&q.deed, told) {
            (Deed::Carry { .. }, _) => self.spoke_to(told, &q.giver),
            (Deed::Take { place }, Told::Took { place: at }) => self
                .world
                .goals
                .get(usize::from(at))
                .is_some_and(|goal| goal.key == *place),
            _ => false,
        }
    }

    /// Whether `told` answers a cell's deed of a body whose cell holds `held` (with `sheet`),
    /// done against a creature of the trial `against` (empty: whoever it tells on).
    fn cell_tells(
        &self,
        cell: Cell,
        against: &str,
        told: Told,
        held: &[u16],
        sheet: &Sheet,
    ) -> bool {
        let against = self.against_creature(against);
        let kind_ok = |creature: EntityId| {
            let key = self.creature_key(creature);
            key.is_some() && against.is_none_or(|a| key == Some(a))
        };
        let own = |a: u16| sheet.kit.abilities.iter().find(|k| k.id.0 == a);
        match (cell, told) {
            (Cell::Guard, Told::Turned { creature }) => !held.is_empty() && kind_ok(creature),
            (Cell::Attack, Told::Struck { ability, creature }) => {
                held.contains(&ability) && kind_ok(creature)
            }
            (Cell::Skill, Told::Begun { ability, master }) => {
                let pupil = match against {
                    Some(_) => master.is_some_and(kind_ok),
                    None => true,
                };
                held.contains(&ability) && pupil
            }
            (Cell::Second | Cell::Spell | Cell::Signature, Told::Struck { ability, creature }) => {
                held.contains(&ability)
                    && own(ability).is_some_and(deals_damage)
                    && kind_ok(creature)
            }
            (Cell::Second | Cell::Spell | Cell::Signature, Told::Carried { ability }) => {
                held.contains(&ability) && own(ability).is_some_and(|a| !deals_damage(a))
            }
            _ => false,
        }
    }

    /// One deed of `body`'s: each quest it answers, or a part of it, is reported, whoever gives
    /// it (two givers' quests of one cell are answered by one deed).
    fn deed(&mut self, body: EntityId, told: Told, thrown: bool) {
        let practising = self.practises_itself(body, thrown);
        let Some(slot) = self.hub_slots.get(&body) else {
            return;
        };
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
            .filter_map(|q| self.tells(q, told, &sheet, practising, (journey, &slot.answering)))
            .collect();
        for key in answered {
            self.answer(body, key, told);
        }
    }

    /// A question answered by `body`, or a part of one: reported to the hub once, as a pass of
    /// its act. It is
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

    /// Whether `key` is a question's act or one of its parts'.
    pub(super) fn is_question(&self, key: &str) -> bool {
        self.pack.is_quest_act(key)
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
        let content = gm_content::load_dir(std::path::Path::new(CONTENT), TickRate::COMBAT);
        a_yard_of(content.expect("content"), &[], ground, body, mode, hands)
    }

    /// [`a_yard`] with `content` for the shipped content, and `people` posted beside the
    /// master and the dummy: a creature's key and how far along x from the spawn, each its
    /// own encounter of its key's name.
    fn a_yard_of(
        content: ContentPack,
        people: &[(&str, f32)],
        ground: bool,
        body: &str,
        mode: Mode,
        hands: [&str; 2],
    ) -> (Run, EntityId) {
        a_yard_with(content, people, &[], (ground, body, mode, hands))
    }

    /// [`a_yard_of`] with `goals` of its own after the room's: a `gm_goal`'s key and how far
    /// along x from the spawn (TB-309: a place where a quest's thing is taken).
    fn a_yard_with(
        content: ContentPack,
        people: &[(&str, f32)],
        goals: &[(&str, f32)],
        (ground, body, mode, hands): (bool, &str, Mode, [&str; 2]),
    ) -> (Run, EntityId) {
        let rate = TickRate::COMBAT;
        let mut world = ZoneWorld::load(std::path::Path::new(ROOM)).expect("the test room");
        let spawn = world.spawns[0];
        world.name = "town".into();
        world
            .goals
            .extend(goals.iter().map(|&(key, x)| gm_bsp::Goal {
                key: key.into(),
                origin: spawn.origin + Vec3::X * x,
            }));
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
        let person = |&(key, x): &(&str, f32)| post(key, key, x);
        world.creature_posts.extend(people.iter().map(person));
        let identity = Identity::generate(&["localhost"]).unwrap();
        let endpoint = quinn::Endpoint::server(
            server_config(&identity).unwrap(),
            "127.0.0.1:0".parse().unwrap(),
        )
        .unwrap();
        let cfg = ZoneConfig {
            rate,
            wild: true,
            content,
            looks: gm_content::looks::Looks::load_dir(std::path::Path::new(CONTENT))
                .expect("looks"),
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

    /// The Body skill answers in a step in which its script runs while a Sparring Master has
    /// the character as his pupil, for a skill that harms (the soldier's) and one that does not
    /// (the sorceress's haste) alike: at its start in his lesson, or at the lesson's first step
    /// when it was running as the lesson began; not out of a lesson, not by where it lands or
    /// how it ends; and a body with no skill to use (a preset of no body) answers nothing.
    #[tokio::test]
    async fn the_body_skill_answers_while_it_runs_as_a_master_s_pupil() {
        let (mut run, id) = a_yard(false, "soldier", Mode::Action, ["sword", "shield"]);
        let master = master(&run);
        let skill = cell(&run, id, Cell::Skill)[0];
        // Not his pupil: begun, landed on him, carried through, nothing.
        begin(&mut run, id, skill);
        run.skills_used();
        run.deeds(&[
            hit(id, master, skill, 0),
            ZoneEvent::Carried {
                actor: id,
                ability: skill,
            },
        ]);
        assert_eq!(answering(&run, id), NONE);
        // The lesson begun while that script still runs (a blow of hers on him): in its
        // first step he has her as his pupil and the skill runs, which he takes for used too.
        let attack = cell(&run, id, Cell::Attack)[0];
        run.direct(&[hit(id, master, attack, 0)]);
        assert_eq!(run.director.master_of(id), Some(master));
        run.skills_used();
        assert!(answering(&run, id).contains(&"toma_body"));
        // Once: the next step of the same script reports nothing more.
        let reported = run.report.questions_answered;
        run.skills_used();
        assert_eq!(run.report.questions_answered, reported);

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
        her_run.skills_used();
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
        run.skills_used();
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

    #[tokio::test]
    async fn a_pupil_s_skill_answers_only_when_begun_after_the_practice() {
        let (mut run, id) = a_yard(true, "soldier", Mode::Action, ["sword", "shield"]);
        let master = master(&run);
        let skill = cell(&run, id, Cell::Skill)[0];
        assert_eq!(run.practice_ask(id, PracticeAsk::Begin), Ok(()));
        let attack = cell(&run, id, Cell::Attack)[0];
        run.direct(&[hit(id, master, attack, 0)]);
        assert_eq!(run.director.master_of(id), Some(master));
        begin(&mut run, id, skill);
        run.skills_used();
        assert_eq!(answering(&run, id), NONE);

        run.zone.player_mut(id).unwrap().mover.mv.origin += Vec3::X * 9000.0;
        run.practice_bounds();
        assert!(!run.hub_slots[&id].practising());
        run.skills_used();
        assert_eq!(
            answering(&run, id),
            NONE,
            "its skill ended with the practice"
        );
        begin(&mut run, id, skill);
        run.skills_used();
        assert_eq!(answering(&run, id), ["toma_body"]);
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

    /// TB-306: a second giver's quest (the prior's, with no letter) of a cell brother Toma asks
    /// of too is answered by the same deed as Toma's, each reported; and the opening, the map
    /// and once are the prior's quest's own as they are Toma's.
    #[tokio::test]
    async fn one_deed_answers_two_givers_of_one_cell() {
        let mut content =
            gm_content::load_dir(std::path::Path::new(CONTENT), TickRate::COMBAT).expect("content");
        let prior = |key: &str, cell: Cell, after: &str| QuestDef {
            key: key.into(),
            giver: "prior".into(),
            deed: Deed::Cell {
                cell,
                against: if cell == Cell::Attack {
                    "yard".into()
                } else {
                    String::new()
                },
            },
            after: after.into(),
            map: "town".into(),
            letter: None,
        };
        let extra = [
            prior("prior_attack", Cell::Attack, ""),
            prior("prior_second", Cell::Second, "yard"),
        ];
        content.quests.extend_from_slice(&extra);
        content.trials.extend(extra.iter().map(QuestDef::act));
        content
            .validate(TickRate::COMBAT)
            .expect("the prior's quests are the pack's");
        let (mut run, id) = a_yard_of(
            content,
            &[],
            false,
            "soldier",
            Mode::Action,
            ["sword", "shield"],
        );
        let attack = cell(&run, id, Cell::Attack)[0];
        let (master, dummy) = (master(&run), dummy(&run));
        run.deeds(&[hit(id, dummy, attack, 0)]);
        assert_eq!(
            answering(&run, id),
            NONE,
            "the prior's is against the master too"
        );
        run.deeds(&[hit(id, master, attack, 0)]);
        assert_eq!(answering(&run, id), ["toma_attack", "prior_attack"]);
        assert_eq!(run.report.questions_answered, 2);
        run.question_answered(Some(id), "prior_attack", true);
        assert!(run.hub_slots[&id].journey.has("prior_attack"));
        // The prior's Second move waits for the Yard, as Toma's does, and answers with it.
        has_passed(&mut run, id, &["prior_attack"]);
        let second = cell(&run, id, Cell::Second)[0];
        run.deeds(&[hit(id, dummy, second, 0)]);
        assert_eq!(answering(&run, id), ["toma_attack"], "before the Yard");
        has_passed(&mut run, id, &["arrival", "yard", "prior_attack"]);
        let second = cell(&run, id, Cell::Second)[0];
        run.deeds(&[hit(id, dummy, second, 0)]);
        assert_eq!(
            answering(&run, id),
            ["toma_attack", "toma_second", "prior_second"]
        );
    }

    /// TB-307: a quest of speaking (the prior's, to the porter and to Sveti Ćiril). `E` at a
    /// person in reach is a part, once, whether or not the giver was heard; a person out of
    /// reach, a body that is no person and a quest not yet open give nothing; with both parts
    /// on the books, `E` at the prior answers the quest, and not before.
    #[tokio::test]
    async fn speaking_to_people_is_a_quest_s_parts_and_the_giver_answers_it() {
        let mut content =
            gm_content::load_dir(std::path::Path::new(CONTENT), TickRate::COMBAT).expect("content");
        let greet = QuestDef {
            key: "greet".into(),
            giver: "prior".into(),
            deed: Deed::Speak {
                to: vec!["porter".into(), "ciril".into()],
            },
            after: "yard".into(),
            map: "town".into(),
            letter: None,
        };
        content.trials.extend(greet.acts());
        content.quests.push(greet);
        content
            .validate(TickRate::COMBAT)
            .expect("the prior's quest is the pack's");
        let people = [("porter", 120.0), ("ciril", 1500.0), ("prior", -120.0)];
        let (mut run, id) = a_yard_of(
            content,
            &people,
            false,
            "soldier",
            Mode::Action,
            ["sword", "shield"],
        );
        let body = |run: &Run, key: &str| run.director.creatures_of(&run.zone, key)[0].0;
        let (porter, ciril, prior) = (
            body(&run, "porter"),
            body(&run, "ciril"),
            body(&run, "prior"),
        );
        // (The porter and the prior beside the character, Sveti Ćiril far off.)
        let here = run.zone.player(id).unwrap().mover.mv.origin;
        for (who, x) in [(porter, 120.0), (prior, -120.0), (ciril, 1500.0)] {
            run.zone.player_mut(who).unwrap().mover.mv.origin = here + Vec3::X * x;
        }
        assert!(run.is_question("greet_porter") && run.is_question("greet"));
        // Not open before the Yard.
        run.on_talk(id, porter);
        assert_eq!(answering(&run, id), NONE, "before the Yard");
        has_passed(&mut run, id, &["arrival", "yard"]);
        // Out of reach, and no person: nothing.
        run.on_talk(id, ciril);
        run.on_talk(id, dummy(&run));
        run.on_talk(id, master(&run));
        assert_eq!(answering(&run, id), NONE);
        // The porter in reach: his part, once.
        run.on_talk(id, porter);
        run.on_talk(id, porter);
        assert_eq!(answering(&run, id), ["greet_porter"]);
        run.question_answered(Some(id), "greet_porter", true);
        assert!(run.hub_slots[&id].journey.has("greet_porter"));
        run.on_talk(id, porter);
        assert_eq!(answering(&run, id), NONE, "a part is written once");
        // The giver with a part still out: nothing.
        run.on_talk(id, prior);
        assert_eq!(answering(&run, id), NONE);
        // Sveti Ćiril come near: his part; then the prior answers the quest.
        run.zone.player_mut(ciril).unwrap().mover.mv.origin =
            run.zone.player(id).unwrap().mover.mv.origin + Vec3::X * 150.0;
        run.on_talk(id, ciril);
        assert_eq!(answering(&run, id), ["greet_ciril"]);
        run.question_answered(Some(id), "greet_ciril", true);
        run.on_talk(id, prior);
        assert_eq!(answering(&run, id), ["greet"]);
        run.question_answered(Some(id), "greet", true);
        run.on_talk(id, prior);
        assert_eq!(answering(&run, id), NONE, "answered once");
        assert_eq!(run.report.questions_answered, 3);
    }

    /// TB-308: a quest of carrying (the prior's thing for the porter). Spoken to, the prior
    /// gives it (a part, once); the porter without it gives nothing, with it answers the quest;
    /// the giver spoken to again takes nothing more.
    #[tokio::test]
    async fn a_thing_is_taken_from_the_giver_and_handed_to_its_receiver() {
        let mut content =
            gm_content::load_dir(std::path::Path::new(CONTENT), TickRate::COMBAT).expect("content");
        let bring = QuestDef {
            key: "bring".into(),
            giver: "prior".into(),
            deed: Deed::Carry {
                to: "porter".into(),
            },
            after: "yard".into(),
            map: "town".into(),
            letter: None,
        };
        content.trials.extend(bring.acts());
        content.quests.push(bring);
        content
            .validate(TickRate::COMBAT)
            .expect("the prior's quest is the pack's");
        let people = [("porter", 0.0), ("prior", 0.0)];
        let (mut run, id) = a_yard_of(
            content,
            &people,
            false,
            "soldier",
            Mode::Action,
            ["sword", "shield"],
        );
        let body = |run: &Run, key: &str| run.director.creatures_of(&run.zone, key)[0].0;
        let (porter, prior) = (body(&run, "porter"), body(&run, "prior"));
        let here = run.zone.player(id).unwrap().mover.mv.origin;
        for (who, x) in [(porter, 120.0), (prior, -120.0)] {
            run.zone.player_mut(who).unwrap().mover.mv.origin = here + Vec3::X * x;
        }
        has_passed(&mut run, id, &["arrival", "yard"]);
        assert!(run.is_question("bring_taken"));
        run.on_talk(id, porter);
        assert_eq!(answering(&run, id), NONE, "nothing to hand over yet");
        run.on_talk(id, prior);
        run.on_talk(id, prior);
        assert_eq!(answering(&run, id), ["bring_taken"]);
        run.question_answered(Some(id), "bring_taken", true);
        run.on_talk(id, prior);
        assert_eq!(answering(&run, id), NONE, "taken once");
        run.on_talk(id, porter);
        assert_eq!(answering(&run, id), ["bring"]);
    }

    /// TB-309: a quest of taking (the prior's stone from a place of the room's own, a goal).
    /// `E` at the place takes it, once, only in reach, only while the quest is open, and only
    /// at the goal of the quest's key; the giver gives nothing, and with the stone answers the
    /// quest. A press a few steps early is made when the body is there.
    #[tokio::test]
    async fn a_thing_is_taken_at_its_place_and_brought_back_to_the_giver() {
        let mut content =
            gm_content::load_dir(std::path::Path::new(CONTENT), TickRate::COMBAT).expect("content");
        let stone = QuestDef {
            key: "stone".into(),
            giver: "prior".into(),
            deed: Deed::Take {
                place: "stones".into(),
            },
            after: "yard".into(),
            map: "town".into(),
            letter: None,
        };
        content.trials.extend(stone.acts());
        content.quests.push(stone);
        content
            .validate(TickRate::COMBAT)
            .expect("the prior's quest is the pack's");
        let goals = [("stones", 600.0), ("pond", -600.0)];
        let yard = (false, "soldier", Mode::Action, ["sword", "shield"]);
        let (mut run, id) = a_yard_with(content, &[("prior", 0.0)], &goals, yard);
        let prior = run.director.creatures_of(&run.zone, "prior")[0].0;
        let place = |run: &Run, key: &str| {
            let i = run.world.goals.iter().position(|g| g.key == key).unwrap();
            (i as u8, run.world.goals[i].origin)
        };
        let ((stones, at), (pond, _)) = (place(&run, "stones"), place(&run, "pond"));
        let stands = |run: &mut Run, by: f32| {
            run.zone.player_mut(id).unwrap().mover.mv.origin = at + Vec3::Y * by;
        };
        stands(&mut run, 0.0);
        assert_eq!(run.short_of(id, Press::Take(stones)), Some(0.0));
        run.on_take(id, stones);
        assert_eq!(answering(&run, id), NONE, "before the Yard");
        has_passed(&mut run, id, &["arrival", "yard"]);
        assert!(run.is_question("stone_taken"));
        // Another goal, no goal, and the giver: nothing taken.
        run.on_take(id, pond);
        run.on_take(id, 200);
        let near = run.zone.player(id).unwrap().mover.mv.origin + Vec3::X * 120.0;
        run.zone.player_mut(prior).unwrap().mover.mv.origin = near;
        run.on_talk(id, prior);
        assert_eq!(answering(&run, id), NONE);
        // Far off: dropped, and no press kept for it.
        stands(&mut run, 2000.0);
        run.on_take(id, stones);
        assert!(run.early_presses.is_empty());
        assert_eq!(answering(&run, id), NONE, "out of reach");
        // A few steps short: kept, and made when the body is there; once.
        let edge = (0..400).map(|y| y as f32).take_while(|&y| {
            stands(&mut run, y);
            run.short_of(id, Press::Take(stones)) == Some(0.0)
        });
        let edge = edge.last().unwrap();
        stands(&mut run, edge + 20.0);
        run.on_take(id, stones);
        assert_eq!(answering(&run, id), NONE, "its steps are on their way");
        stands(&mut run, 0.0);
        run.early_presses();
        assert_eq!(
            answering(&run, id),
            ["stone_taken"],
            "made when it is there"
        );
        run.on_take(id, stones);
        assert_eq!(answering(&run, id), ["stone_taken"], "once");
        run.question_answered(Some(id), "stone_taken", true);
        run.on_take(id, stones);
        assert_eq!(answering(&run, id), NONE, "taken once");
        // Back at the giver: the answer.
        run.zone.player_mut(prior).unwrap().mover.mv.origin = at + Vec3::X * 120.0;
        run.on_talk(id, prior);
        assert_eq!(answering(&run, id), ["stone"]);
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
