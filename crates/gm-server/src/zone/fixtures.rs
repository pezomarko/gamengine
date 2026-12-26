//! Doors and chests (START.md 5, "Doors"), the zone's side: the state of every fixture of
//! its map, who may press `E` at one and what he is told when he may not, what a chest
//! holds of its room's kill until it is opened, and the one wall everybody is traced
//! against ([`walled`]).
//!
//! - **The raid's.** A door, a chest and a key belong to nobody: they are the zone's state
//!   until the dungeon is made new. "The raid holds the key of a door" is "the chest whose
//!   key is for it is open, and the door is shut" (`Fixtures::key_held`). Anybody in the room
//!   may press; nobody who leaves can strand anybody.
//! - **A chest is its room's.** It is `guarded` until the encounter it names is cleared
//!   (`DirectorEvent::Encounter`), then `ready`. A fight that is reset was never cleared.
//! - **What a chest holds** is the drop of its room's kill, worked out at the kill as it
//!   always was, by character: it goes to the hub when the chest is opened, or before
//!   anybody it owes leaves, whichever is first, and its answer is waited for before a
//!   leaving the zone itself causes. Nobody loses a drop to a scene, a mate or a clock.
//! - **No scene is needed.** A press whose kind names no scene the pack has is done at
//!   once: the state with its kind's own motion, then the giving.

use gm_core::fixture::{FixtureIs, FixtureWorld, Fixtures, Motion, chest, door};
use gm_core::tick::Tick;
use gm_core::trace::CollisionWorld;
use gm_words::fixture as said;

use super::*;
use crate::world::ZoneWorld;

/// A second press at a door that waits for a mate goes on without him for this long.
const DOOR_WAIT_MS: u32 = 10_000;
/// A leaving that waits for a drop's report waits this long at most.
pub(super) const DROP_WAIT: Duration = Duration::from_secs(8);

/// One share of a held drop: whose it is (the character, taken at the kill: a body may be
/// gone when the chest is opened), by what name, and what.
struct Share {
    character: Option<CharacterId>,
    body: EntityId,
    name: String,
    items: Vec<String>,
    coin: u32,
}

/// What a chest holds of its room's kill.
struct HeldDrop {
    encounter: String,
    reference: i64,
    shares: Vec<Share>,
}

/// What the hub is told of a kill: its reference, the parts and the coin by character.
type Granted = (i64, Vec<(CharacterId, String)>, Vec<(CharacterId, i64)>);

/// The zone's fixtures.
#[derive(Default)]
pub(super) struct Fixed {
    pub(super) all: Fixtures,
    /// By the chest's number.
    held: BTreeMap<usize, HeldDrop>,
    /// The kills whose report the hub has not answered, and since when.
    out: BTreeMap<i64, Instant>,
    /// Who was told at which door that a mate is not there, and until which tick his next
    /// press goes on without them.
    waits: HashMap<EntityId, (usize, Tick)>,
    /// Travels that wait for a drop's report: who, where to, and since when.
    leaving: Vec<(EntityId, String, Instant)>,
    /// The wash a character still owed when his body left (a dropped line between the
    /// Antechamber's fight and its shrine): kept for the body he comes back in, until the
    /// dungeon is made new.
    owed: HashMap<CharacterId, gm_ai::director::OwedWash>,
    /// The bodies that came back owing one: the shrine takes it from them without the
    /// venom, which went with the body that had it.
    back: HashSet<EntityId>,
}

/// The map's world with what is solid of its fixtures now: what every body, bolt, blow,
/// sight line and mind of this zone is traced against.
pub(super) fn walled<'a>(
    world: &'a ZoneWorld,
    fixed: &'a Fixed,
) -> FixtureWorld<'a, dyn CollisionWorld + 'a> {
    fixed.all.world(world.collision())
}

/// A fixture's state as the wire says it.
fn wire(now: &gm_core::fixture::Now) -> control::FixtureNow {
    control::FixtureNow {
        state: now.state,
        since: now.since,
        over: now.over,
        ease: now.ease,
    }
}

impl Fixed {
    /// The fixtures the map places, of the pack's kinds. A chest whose encounter has no
    /// creature in this zone has no guards: it begins `ready`.
    pub(super) fn of(world: &ZoneWorld, pack: &ContentPack, tick: Tick) -> Fixed {
        let placed = gm_bsp::fixtures::placed(&world.fixtures, &pack.fixtures);
        let mut fixed = Fixed {
            all: Fixtures::new(placed, &pack.fixtures),
            ..Fixed::default()
        };
        fixed.unguarded(world, tick);
        fixed
    }

    fn unguarded(&mut self, world: &ZoneWorld, tick: Tick) {
        let guarded = |fight: &str| {
            let posts = world.creature_posts.iter();
            posts
                .map(|p| encounter_base(&p.encounter))
                .any(|e| e == fight)
        };
        for i in 0..self.all.len() {
            let fight = &self.all.placed()[i].encounter;
            if self.all.is(i) == Some(FixtureIs::Chest) && !guarded(fight) {
                self.all.set(i, chest::READY, Motion::NONE, tick);
            }
        }
    }

    /// The chest an encounter guards.
    fn chest_of(&self, encounter: &str) -> Option<usize> {
        let base = encounter_base(encounter);
        let placed = self.all.placed().iter();
        let mut chests = placed
            .enumerate()
            .filter(|(i, _)| self.all.is(*i) == Some(FixtureIs::Chest));
        chests.find(|(_, p)| p.encounter == base).map(|(i, _)| i)
    }

    /// The chests that hold something for a character.
    fn owing(&self, character: CharacterId) -> Vec<usize> {
        let his = |d: &HeldDrop| d.shares.iter().any(|s| s.character == Some(character));
        let held = self.held.iter().filter(|(_, d)| his(d));
        held.map(|(chest, _)| *chest).collect()
    }

    /// Whether a report of a kill is still out.
    pub(super) fn reports_out(&self) -> bool {
        !self.out.is_empty()
    }
}

impl Run {
    /// Once a tick: a door whose motion is over stops being a wall; travels that waited
    /// for a drop's report go on when it is answered, or after `DROP_WAIT`.
    pub(super) fn step_fixtures(&mut self) {
        self.fixed.all.step(self.zone.tick);
        if self.fixed.leaving.is_empty() {
            return;
        }
        let now = Instant::now();
        self.fixed
            .out
            .retain(|_, since| now.duration_since(*since) < DROP_WAIT);
        let answered = !self.fixed.reports_out();
        let due = |since: &Instant| answered || now.duration_since(*since) >= DROP_WAIT;
        let (go, wait): (Vec<_>, Vec<_>) = std::mem::take(&mut self.fixed.leaving)
            .into_iter()
            .partition(|(_, _, since)| due(since));
        self.fixed.leaving = wait;
        for (id, to_zone, _) in go {
            self.on_travel(id, to_zone);
        }
    }

    /// A fixture goes to `state` by `motion`, and everybody is told. `false`: it was there
    /// already, or there is no such fixture or state.
    pub(super) fn fixture_set(&mut self, fixture: usize, state: u8, motion: Motion) -> bool {
        if !self.fixed.all.set(fixture, state, motion, self.zone.tick) {
            return false;
        }
        let key = &self.fixed.all.placed()[fixture].key;
        info!(fixture = %key, state, ticks = motion.ticks, "a fixture changed its state");
        self.tell_fixture(fixture);
        true
    }

    /// Everybody is told a fixture's state as it is now.
    fn tell_fixture(&self, fixture: usize) {
        let Some(now) = self.fixed.all.now().get(fixture) else {
            return;
        };
        let news = FromZone::Fixture {
            index: fixture as u8,
            now: wire(now),
        };
        for s in self.sessions.values() {
            s.send_control(news.clone());
        }
    }

    /// One body is told every fixture's state (an arrival's, before it moves; everybody's
    /// when the dungeon is made new), and an arrival in a raid under way what was won.
    pub(super) fn tell_fixtures(&self, id: EntityId) {
        let Some(s) = self
            .sessions
            .get(&id)
            .filter(|_| !self.fixed.all.is_empty())
        else {
            return;
        };
        let all = self.fixed.all.now().iter().map(wire).collect();
        s.send_control(FromZone::Fixtures(all));
        if let Some(line) = self.raid_under_way() {
            zone_line(s, line);
        }
    }

    /// The dungeon made new (D3 calls it, after `Director::renew`): every fixture in its
    /// first state at once, a chest without guards `ready`, nothing held, and whoever is
    /// here told.
    #[expect(dead_code, reason = "the raid's making new calls it: zone/raid.rs, D3")]
    pub(super) fn renew_fixtures(&mut self) {
        let tick = self.zone.tick;
        let chests: Vec<usize> = self.fixed.held.keys().copied().collect();
        for chest in chests {
            self.settle_chest(chest, None);
        }
        self.fixed.all.renew(tick);
        self.fixed.unguarded(&self.world, tick);
        self.fixed.waits.clear();
        self.fixed.owed.clear();
        self.fixed.back.clear();
        let ids: Vec<EntityId> = self.sessions.keys().copied().collect();
        for id in ids {
            self.tell_fixtures(id);
        }
    }

    /// A body leaves the director's care (its line dropped, it travels, another took its
    /// place): the director forgets it, and what it still owed of a wash is kept by its
    /// character (`character`: whose it was, where the hub's slot is gone already).
    pub(super) fn human_gone(&mut self, id: EntityId, character: Option<CharacterId>) {
        let owed = self.director.human_left(&mut self.zone, id);
        self.fixed.back.remove(&id);
        let slot = self.hub_slots.get(&id).map(|slot| slot.character);
        let character = character.or(slot);
        if let (false, Some(character)) = (owed.is_empty(), character) {
            self.fixed.owed.insert(character, owed);
        }
    }

    /// An arrival whose character left owing a wash owes it again in this body.
    pub(super) fn owes_again(&mut self, id: EntityId) {
        let character = self.hub_slots.get(&id).map(|slot| slot.character);
        if let Some(owed) = character.and_then(|c| self.fixed.owed.remove(&c)) {
            self.director.owes_again(id, owed);
            self.fixed.back.insert(id);
        }
    }

    /// Whether the shrine has a wash to take from a body without venom on it, and takes
    /// it as asked: he came back owing one.
    pub(super) fn came_back_owing(&mut self, id: EntityId) -> bool {
        self.fixed.back.remove(&id)
    }

    /// `DirectorEvent::Encounter { state: Cleared }`: the chest its creatures guarded is
    /// `ready`.
    pub(super) fn chest_ready(&mut self, encounter: &str) {
        if let Some(chest) = self.fixed.chest_of(encounter)
            && self.fixed.all.state(chest) == Some(chest::GUARDED)
        {
            self.fixture_set(chest, chest::READY, Motion::NONE);
        }
    }

    /// `ClientEvent::Use`: `E` at a fixture.
    pub(super) fn on_use(&mut self, id: EntityId, fixture: u8) {
        let fixture = fixture as usize;
        match self.may_use(id, fixture) {
            Ok(()) => self.open_fixture(fixture, id),
            Err(why) => {
                if let (Some(s), false) = (self.sessions.get(&id), why.is_empty()) {
                    zone_line(s, why);
                }
            }
        }
    }

    /// Whether `E` at a fixture is taken, and what he is told when it is not (nothing, for
    /// a press that no client offers: out of reach, or at an open door). The order of the
    /// refusals: what the fixture itself says; the wash; the fight; a mate who is not at
    /// the door.
    fn may_use(&mut self, id: EntityId, fixture: usize) -> Result<(), String> {
        let tick = self.zone.tick;
        let (Some(p), Some(is)) = (self.zone.player(id), self.fixed.all.is(fixture)) else {
            return Err(String::new());
        };
        let feet = p.mover.mv.origin + Vec3::Z * Hull::Player.mins().z;
        // (Who is in a scene is held: his `E` is for nothing until it is over.)
        if !p.alive || p.ghost || p.staged.is_some() || !self.fixed.all.in_reach(fixture, feet) {
            return Err(String::new());
        }
        let (all, placed) = (&self.fixed.all, &self.fixed.all.placed()[fixture]);
        match (is, all.state(fixture).unwrap_or(0)) {
            (FixtureIs::Chest, chest::GUARDED) => return Err(said::guarded().into()),
            (FixtureIs::Chest, chest::OPEN) => {
                let door = placed.opens.filter(|d| all.state(*d) == Some(door::SHUT));
                let door = door.map(|d| all.placed()[d].key.as_str());
                return Err(said::empty(door));
            }
            (FixtureIs::Chest, _) if self.director.owes(id, &placed.encounter) => {
                return Err(said::wash().into());
            }
            (FixtureIs::Door, door::OPEN) => return Err(String::new()),
            (FixtureIs::Door, _) if !all.key_held(fixture, tick) => {
                let chest = all.opened_by(fixture).map(|c| all.placed()[c].key.as_str());
                return Err(said::locked(chest));
            }
            _ => {}
        }
        let kind = self.pack.fixtures.get(placed.kind);
        let calm = kind.map_or(2.0, |k| k.calm_s);
        let calm = self.zone.rate.ms_to_ticks((calm * 1000.0) as u32);
        if p.struck_within(tick, calm) {
            return Err(w(W::SaidNotInFightText).into());
        }
        if self.director.engaged(id) {
            return Err(w(W::SaidBuildFightGoesOnText).into());
        }
        if is == FixtureIs::Door {
            self.door_waits(id, fixture)?;
        }
        Ok(())
    }

    /// A door waits once for a mate who is not at it (START.md 5, "Doors": who is behind
    /// his party): somebody of the presser's party is alive in this zone and not in the
    /// door's room. He is named, and a second press within `DOOR_WAIT_MS` goes on.
    fn door_waits(&mut self, id: EntityId, door: usize) -> Result<(), String> {
        let tick = self.zone.tick;
        let pressed = self.fixed.waits.remove(&id);
        if pressed
            .is_some_and(|(at, until)| at == door && gm_core::sim::tick_delta(until, tick) >= 0)
        {
            return Ok(());
        }
        let Some(party) = self.zone.player(id).map(|p| p.party) else {
            return Ok(());
        };
        let room = &self.fixed.all.placed()[door].room;
        let inside = |at: Vec3| {
            let boxes = self.world.areas.iter().filter(|a| &a.key == room);
            room.is_empty() || boxes.clone().any(|a| a.contains(at))
        };
        let away = self.sessions.iter().find(|(mate, _)| {
            let body = self.zone.player(**mate);
            **mate != id
                && body.is_some_and(|p| {
                    p.party == party && p.alive && !p.ghost && !inside(p.mover.mv.origin)
                })
        });
        let Some((_, mate)) = away else {
            return Ok(());
        };
        let until = tick.wrapping_add(self.zone.rate.ms_to_ticks(DOOR_WAIT_MS));
        let why = said::wait(&mate.name);
        self.fixed.waits.insert(id, (door, until));
        Err(why)
    }

    /// What `E` does at a fixture, once it is taken: the fixture opens by its kind's own
    /// motion, and a chest gives what it holds. (Where the kind's press names a scene of
    /// the pack, the scenes' runner is asked here instead, sets the state at its beat and
    /// calls the giving: docs/SCENES.md 7.)
    fn open_fixture(&mut self, fixture: usize, by: EntityId) {
        let Some(is) = self.fixed.all.is(fixture) else {
            return;
        };
        if let Some(ask) = self.scene_at(fixture, by) {
            // The scene sets the state at its beat and gives at its gift, each once,
            // whatever ends it; refused, nothing has happened and he reads why.
            if let (Err(why), Some(s)) = (self.scene_begin(ask), self.sessions.get(&by)) {
                zone_line(s, why);
            }
            return;
        }
        let kind = self
            .pack
            .fixtures
            .get(self.fixed.all.placed()[fixture].kind);
        let into = kind.and_then(|k| k.states.get(is.open() as usize));
        let motion = into.map_or(Motion::NONE, |s| Motion {
            ticks: self
                .zone
                .rate
                .ms_to_ticks((s.secs * 1000.0) as u32)
                .min(u16::MAX as Tick) as u16,
            ease: s.ease,
        });
        if self.fixture_set(fixture, is.open(), motion) && is == FixtureIs::Chest {
            self.settle_chest(fixture, None);
        }
    }

    /// The scene `E` starts at a fixture in the state it is in, if its kind names one and
    /// the pack has that row: about the fixture, in its frame and room, with the words and
    /// the thing the row shows (a chest's: the name and the model of the key it holds; a
    /// door's: the place beyond it, and its key), the set of marks the map names for a
    /// place with little room, and for a chest the giving of what it holds.
    fn scene_at(&self, fixture: usize, by: EntityId) -> Option<scenes::SceneAsk> {
        let (all, placed) = (&self.fixed.all, &self.fixed.all.placed()[fixture]);
        let kind = self.pack.fixtures.get(placed.kind)?;
        let press = &kind.states.get(all.state(fixture)? as usize)?.press;
        if press.is_empty() || !self.pack.scenes.iter().any(|s| &s.key == press) {
            return None;
        }
        let chest = kind.is == FixtureIs::Chest;
        // The door this is about: itself, or the one a chest's key is for.
        let door = match chest {
            true => placed.opens,
            false => Some(fixture),
        };
        let door = door.map(|d| &all.placed()[d]);
        let key = door.and_then(|d| self.pack.fixtures.get(d.kind));
        let key_model = key.map(|k| k.key_model.clone()).filter(|m| !m.is_empty());
        let key_ink = key.and_then(|k| k.key_ink);
        let word = door.map(|d| match chest {
            true => said::key(&d.key).to_string(),
            false => said::beyond(&d.key).to_string(),
        });
        let marks = self
            .world
            .fixtures
            .get(fixture)
            .map(|post| post.marks.clone());
        let gift: Option<scenes::Gift> = chest.then(|| {
            let give: scenes::Gift = Box::new(move |run: &mut Run, _: &scenes::Given| {
                run.settle_chest(fixture, None);
            });
            give
        });
        Some(scenes::SceneAsk {
            scene: press.clone(),
            anchor: scenes::Anchor::Fixture {
                index: fixture as u8,
                frame: gm_core::scene::Frame::new(placed.origin, placed.yaw, placed.scale),
                room: placed.room.clone(),
                points: kind.points.clone(),
            },
            trigger: by,
            words: word.into_iter().collect(),
            thing: key_model,
            ink: key_ink,
            set: marks.filter(|m| !m.is_empty()),
            gift,
        })
    }

    /// `DirectorEvent::Loot` of an encounter a chest guards: the chest holds it. `Err`
    /// gives the grants back: no chest guards that encounter, or it is open already.
    pub(super) fn hold_loot(
        &mut self,
        encounter: &str,
        reference: i64,
        grants: Vec<gm_ai::director::LootGrant>,
    ) -> Result<(), Vec<gm_ai::director::LootGrant>> {
        let chest = self.fixed.chest_of(encounter);
        let Some(chest) = chest.filter(|c| self.fixed.all.state(*c) != Some(chest::OPEN)) else {
            return Err(grants);
        };
        let share = |g: gm_ai::director::LootGrant| Share {
            character: self.hub_slots.get(&g.human).map(|slot| slot.character),
            name: self
                .sessions
                .get(&g.human)
                .map_or_else(String::new, |s| s.name.clone()),
            body: g.human,
            items: g.items,
            coin: g.coin,
        };
        let drop = HeldDrop {
            encounter: encounter.to_string(),
            reference,
            shares: grants.into_iter().map(share).collect(),
        };
        info!(
            encounter,
            chest,
            shares = drop.shares.len(),
            "a chest holds the drop"
        );
        self.fixed.held.insert(chest, drop);
        Ok(())
    }

    /// What a chest holds goes out: everybody it owes who is here is told his share, and
    /// the hub is told the kill. `early`: the name of who is leaving before it was opened;
    /// the others are told why their shares come now.
    fn settle_chest(&mut self, chest: usize, early: Option<&str>) {
        if let Some((reference, items, coins)) = self.give(chest, early) {
            self.report_kill(reference, items, coins);
        }
    }

    /// The telling of [`Run::settle_chest`], and what the hub is to be told: the kill's
    /// reference, the parts and the coin by character.
    fn give(&mut self, chest: usize, early: Option<&str>) -> Option<Granted> {
        let drop = self.fixed.held.remove(&chest)?;
        let key = self.fixed.all.placed()[chest].key.clone();
        let mut items: Vec<(CharacterId, String)> = Vec::new();
        let mut coins: Vec<(CharacterId, i64)> = Vec::new();
        for share in &drop.shares {
            self.report.loot_items += share.items.len() as u64;
            let body = match share.character {
                Some(character) => self.body_of(character),
                None => Some(share.body),
            };
            if let Some(s) = body.and_then(|b| self.sessions.get(&b)) {
                if let Some(name) = early.filter(|n| *n != share.name) {
                    zone_line(s, said::shared_early(name, &key));
                }
                s.send_control(FromZone::Loot {
                    encounter: encounter_base(&drop.encounter).to_string(),
                    items: share.items.clone(),
                    coin: share.coin,
                });
            }
            if let Some(character) = share.character {
                items.extend(share.items.iter().map(|m| (character, m.clone())));
                if share.coin > 0 {
                    coins.push((character, share.coin as i64));
                }
            }
        }
        Some((drop.reference, items, coins))
    }

    /// The zone stops: what its chests still hold is reported and the hub's answer waited
    /// for here, before anybody is saved (`Run::finish`).
    pub(super) async fn settle_at_the_end(&mut self) {
        let chests: Vec<usize> = self.fixed.held.keys().copied().collect();
        for chest in chests {
            let (Some((reference, items, coins)), Some(link)) =
                (self.give(chest, None), self.cfg.hub.clone())
            else {
                continue;
            };
            if let Err(e) = link.grant_kill(reference, items, coins).await {
                warn!(
                    reference,
                    "the drop of a kill is lost as the zone stops: {e}"
                );
            }
        }
    }

    /// One report a kill, repeated until the hub answers; the hub pays a reference once
    /// (ECONOMY.md 9). The answer comes back as `ClientEvent::KillAnswered`.
    pub(super) fn report_kill(
        &mut self,
        reference: i64,
        items: Vec<(CharacterId, String)>,
        coins: Vec<(CharacterId, i64)>,
    ) {
        let Some(link) = self.cfg.hub.clone() else {
            return;
        };
        if items.is_empty() && coins.is_empty() {
            return;
        }
        self.fixed.out.insert(reference, Instant::now());
        let tx = self.event_tx.clone();
        tokio::spawn(async move {
            match link.grant_kill(reference, items, coins).await {
                Ok(true) => {}
                Ok(false) => info!(reference, "the kill was already paid"),
                Err(e) => warn!(reference, "the drop of a kill is lost: {e}"),
            }
            let _ = tx.send(ClientEvent::KillAnswered { reference }).await;
        });
    }

    /// `ClientEvent::KillAnswered`.
    pub(super) fn on_kill_answered(&mut self, reference: i64) {
        self.fixed.out.remove(&reference);
    }

    /// Every chest gives what it holds, now (the raid closes; the zone stops; the dungeon
    /// is made new). `true`: a report is still out; D3's sweep asks again until it is not.
    #[expect(dead_code, reason = "the raid's closing calls it: zone/raid.rs, D3")]
    pub(super) fn settle_chests(&mut self) -> bool {
        let chests: Vec<usize> = self.fixed.held.keys().copied().collect();
        for chest in chests {
            self.settle_chest(chest, None);
        }
        self.fixed.reports_out()
    }

    /// A body is about to leave the zone (a travel it asked for, a line that dropped, a
    /// kick): the chests that hold something for its character give it now, so that the
    /// report is out before the hub hears that he has gone. `true`: a report is out.
    pub(super) fn settle_for(&mut self, id: EntityId) -> bool {
        let Some(character) = self.hub_slots.get(&id).map(|slot| slot.character) else {
            return false;
        };
        let name = self
            .sessions
            .get(&id)
            .map_or_else(String::new, |s| s.name.clone());
        for chest in self.fixed.owing(character) {
            self.settle_chest(chest, Some(&name));
        }
        self.fixed.reports_out()
    }

    /// `on_travel`'s first question: a travel asked while a chest still holds his share
    /// waits for the report's answer (`step_fixtures` asks again). `true`: it waits.
    pub(super) fn travel_waits(&mut self, id: EntityId, to_zone: &str) -> bool {
        if self.fixed.leaving.iter().any(|(who, ..)| *who == id) {
            return true;
        }
        let slot = self
            .hub_slots
            .get(&id)
            .filter(|slot| slot.ghost_since.is_none());
        let Some(character) = slot.map(|slot| slot.character) else {
            return false;
        };
        if self.fixed.owing(character).is_empty() || !self.settle_for(id) {
            return false;
        }
        self.fixed
            .leaving
            .push((id, to_zone.to_string(), Instant::now()));
        true
    }

    /// A game master's word (GM.md 2): a fixture's state set at once, whatever its rules.
    pub(super) fn gm_fixture(&mut self, fixture: u8, state: u8) -> Result<(), String> {
        let fixture = fixture as usize;
        let Some(is) = self.fixed.all.is(fixture) else {
            return Err(format!("this map has {} fixtures", self.fixed.all.len()));
        };
        if state as usize >= is.states().len() {
            return Err(format!("its states are {}", is.states().join(", ")));
        }
        self.fixture_set(fixture, state, Motion::NONE);
        Ok(())
    }

    /// What an arrival in a raid under way is told (the rooms already won, by their
    /// places), if any is.
    pub(super) fn raid_under_way(&self) -> Option<String> {
        let all = &self.fixed.all;
        let won = |i: &usize| {
            all.is(*i) == Some(FixtureIs::Chest) && all.state(*i) != Some(chest::GUARDED)
        };
        let guarded = |i: &usize| {
            let fight = &all.placed()[*i].encounter;
            let posts = self.world.creature_posts.iter();
            posts
                .map(|p| encounter_base(&p.encounter))
                .any(|e| e == fight)
        };
        let rooms: Vec<&str> = (0..all.len())
            .filter(won)
            .filter(guarded)
            .map(|i| all.placed()[i].room.as_str())
            .collect();
        (!rooms.is_empty()).then(|| said::under_way(&rooms))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zone::practice::tests::a_yard;
    use gm_ai::director::LootGrant;
    use gm_core::vocab::Mode;
    use gm_net::transport::{Identity, server_config};

    const DUNGEON: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../assets/maps/built/dungeon.bsp"
    );
    const CONTENT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");

    /// A wild zone of the dungeon with the shipped content and no hub behind it, where only
    /// the encounters `kept` have anybody on their posts, and a Soldier in it with a hub's
    /// slot (character 7) who stands before the Gate's chest.
    fn a_dungeon(kept: &[&str]) -> (Run, EntityId) {
        let mut world = ZoneWorld::load(std::path::Path::new(DUNGEON)).expect("the dungeon");
        world
            .creature_posts
            .retain(|p| kept.contains(&p.encounter.as_str()));
        let identity = Identity::generate(&["localhost"]).unwrap();
        let endpoint = quinn::Endpoint::server(
            server_config(&identity).unwrap(),
            "127.0.0.1:0".parse().unwrap(),
        )
        .unwrap();
        let content = std::path::Path::new(CONTENT);
        let cfg = ZoneConfig {
            wild: true,
            content: gm_content::load_dir(content, TickRate::COMBAT).expect("content"),
            looks: gm_content::looks::Looks::load_dir(content).expect("looks"),
            ..ZoneConfig::default()
        };
        let mut run = Run::start(cfg, Arc::new(world), endpoint, None);
        let def = run.pack.bodies.iter().find(|b| b.key == "soldier").unwrap();
        let choice = control::BodyChoice {
            body: "soldier".into(),
            mode: Mode::Action,
            attributes: def.suggested,
            aspects: gm_core::matrix::Aspects::NONE,
            actives: Vec::new(),
        };
        let build = choice.build(&run.pack).unwrap();
        let id = run.zone.add_player_at(build, 1, Vec3::ZERO, 0.0);
        // A hub's slot as the yard's tests make one.
        let (mut yard, in_yard) = a_yard(false, "soldier", Mode::Action, "starter_sword");
        let slot = yard.hub_slots.remove(&in_yard).unwrap();
        run.hub_slots.insert(id, slot);
        stand_at(&mut run, id, "chest_gate");
        (run, id)
    }

    /// The body is put before a fixture, in its reach: a door's on its party's side.
    fn stand_at(run: &mut Run, id: EntityId, key: &str) {
        let fixture = run.fixed.all.named(key).unwrap();
        let placed = &run.fixed.all.placed()[fixture];
        let before = match run.fixed.all.is(fixture) {
            Some(FixtureIs::Door) => -40.0,
            _ => 40.0,
        };
        let feet = placed.to_map(Vec3::X * before);
        let yaw = placed.yaw;
        run.zone
            .put_at(id, feet - Vec3::Z * Hull::Player.mins().z, yaw);
    }

    fn step(run: &mut Run) {
        run.zone.step(&walled(&run.world, &run.fixed));
        run.step_fixtures();
        let events: Vec<ZoneEvent> = run.zone.events.drain(..).collect();
        run.scenes_step(&events);
    }

    /// `E` at the fixture, and the zone runs until whatever it started is over (a scene
    /// of the pack, and the fixture's own motion).
    fn press(run: &mut Run, id: EntityId, key: &str) {
        let fixture = run.fixed.all.named(key).unwrap();
        stand_at(run, id, key);
        run.on_use(id, fixture as u8);
        for _ in 0..run.zone.rate.ms_to_ticks(12_000) {
            step(run);
        }
    }

    fn state(run: &Run, key: &str) -> u8 {
        let fixture = run.fixed.all.named(key).unwrap();
        assert!(run.fixed.all.at_rest(fixture, run.zone.tick), "{key} moves");
        run.fixed.all.state(fixture).unwrap()
    }

    fn refused(run: &mut Run, id: EntityId, key: &str) -> String {
        let fixture = run.fixed.all.named(key).unwrap();
        stand_at(run, id, key);
        run.may_use(id, fixture).expect_err("it is refused")
    }

    /// The table of `E` (START.md 5, "Doors"), on the shipped dungeon: a chest nobody guards
    /// is ready from the start and one that is guarded says so; a door says where its key
    /// lies; out of reach nothing is said; a chest opens, then its door, each through the
    /// scene the pack has for it, and the door is a wall until it stands open; an open
    /// chest says what its key is for while that door is shut, and that it is empty after.
    #[tokio::test]
    async fn e_opens_a_ready_chest_and_then_its_door_and_says_why_not() {
        let (mut run, id) = a_dungeon(&["warden"]);
        let ready = ["chest_gate", "chest_hall", "chest_antechamber"];
        assert!(ready.iter().all(|c| state(&run, c) == chest::READY));
        assert_eq!(state(&run, "chest_warden"), chest::GUARDED);
        assert_eq!(refused(&mut run, id, "chest_warden"), said::guarded());
        assert_eq!(
            refused(&mut run, id, "door_hall"),
            said::locked(Some("chest_gate"))
        );
        // Out of reach (he stands at the door): no word, and nothing happens.
        let chest = run.fixed.all.named("chest_gate").unwrap();
        assert_eq!(run.may_use(id, chest), Err(String::new()));
        run.on_use(id, chest as u8);
        assert_eq!(state(&run, "chest_gate"), chest::READY);

        let walls = run.fixed.all.solids_at(run.zone.tick).len();
        press(&mut run, id, "chest_gate");
        assert_eq!(state(&run, "chest_gate"), chest::OPEN);
        // (Through the pack's scene: he was told its start, with the name of the key.)
        let shown = |(to, msg): &(EntityId, FromZone)| match msg {
            FromZone::Scene(start) if *to == id => Some(start.words.clone()),
            _ => None,
        };
        let scenes: Vec<Vec<String>> = run.scenes.said.iter().filter_map(shown).collect();
        assert_eq!(scenes, [[said::key("door_hall").to_string()]]);
        assert_eq!(
            refused(&mut run, id, "chest_gate"),
            said::empty(Some("door_hall"))
        );
        // The door: shut and a wall while he asks; open, and one wall fewer, afterwards.
        assert_eq!(state(&run, "door_hall"), door::SHUT);
        assert_eq!(run.fixed.all.solids_at(run.zone.tick).len(), walls);
        press(&mut run, id, "door_hall");
        assert_eq!(state(&run, "door_hall"), door::OPEN);
        assert_eq!(run.fixed.all.solids_at(run.zone.tick).len(), walls - 1);
        assert_eq!(refused(&mut run, id, "door_hall"), "");
        assert_eq!(refused(&mut run, id, "chest_gate"), said::empty(None));
        // The next door is no business of this key.
        assert_eq!(
            refused(&mut run, id, "door_antechamber"),
            said::locked(Some("chest_hall"))
        );
    }

    /// What the Warden drops is his chest's from his fall on, by character, and goes out
    /// once: when the chest is opened. An opened chest holds nothing more.
    #[tokio::test]
    async fn the_wardens_drop_is_held_by_his_chest_and_goes_out_once() {
        let (mut run, id) = a_dungeon(&["warden"]);
        let grant = || LootGrant {
            human: id,
            items: vec!["warden_plate".into()],
            coin: 2,
        };
        let chest = run.fixed.all.named("chest_warden").unwrap();
        assert!(run.hold_loot("warden", 77, vec![grant()]).is_ok());
        assert_eq!(run.fixed.owing(7), [chest]);
        // Guarded still (the test felled nobody): nothing goes out for his `E`.
        stand_at(&mut run, id, "chest_warden");
        run.on_use(id, chest as u8);
        assert_eq!(run.fixed.owing(7), [chest]);
        run.chest_ready("warden");
        press(&mut run, id, "chest_warden");
        assert_eq!(state(&run, "chest_warden"), chest::OPEN);
        assert!(run.fixed.owing(7).is_empty() && run.fixed.held.is_empty());
        assert_eq!(run.report.loot_items, 1, "his part was given, once");
        // A kill told after the chest is open is not the chest's to hold.
        assert_eq!(
            run.hold_loot("warden", 78, vec![grant()]),
            Err(vec![grant()])
        );
    }

    /// Who leaves before the chest is opened has his share on the way out (the hub pays
    /// who was in the zone last), and so have the others it owes: once.
    #[tokio::test]
    async fn who_leaves_before_the_chest_is_opened_has_his_share_as_he_goes() {
        let (mut run, id) = a_dungeon(&["warden"]);
        let grant = LootGrant {
            human: id,
            items: vec!["warden_plate".into()],
            coin: 2,
        };
        assert!(run.hold_loot("warden", 77, vec![grant]).is_ok());
        let given = run.give(run.fixed.owing(7)[0], Some("Somebody"));
        let plate = vec![(7, "warden_plate".to_string())];
        assert_eq!(given, Some((77, plate, vec![(7, 2)])));
        // Nothing is left to give: not as he goes, not as the zone stops.
        assert!(!run.settle_for(id) && run.fixed.held.is_empty());
        run.settle_at_the_end().await;
        assert_eq!(run.report.loot_items, 1);
    }
}
