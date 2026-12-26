//! The raid (START.md 5, "Doors"): one life of a dungeon, from the moment it is made new to
//! the next, by its map's row of `raid.toml`. The owner's word (2026-12-25): "no standing up,
//! dungeon reset should happen when everyone leaves dungeon, which should happen automatically
//! after 3 minutes after death of final boss. So 3 min -> auto teleport to town -> everything
//! respawns for the next raiders".
//!
//! - **New when it is empty** (`Run::renew`): every encounter whole on its posts, every chest
//!   and door as at the start, nothing in the air or on the ground. At once when the last one
//!   travelled out; when somebody was *lost* (a dropped line, a closed window, a kick), his
//!   place is kept `empty_s` for him or for his party, never past the clock and never against
//!   a stranger, whose arrival makes it new.
//! - **What a lost raider owed is his when he is back**: the wash of a fight he had won, with
//!   the venom.
//! - **The clock** starts when the raid's last encounter falls, or when the raid is older than
//!   `longest_s`. Everybody is told the time (`FromZone::Closing`), again at `tell_s`; the hub
//!   sends nobody here while it runs and somebody is inside.
//! - **The taking home** begins at its end and is a state, not a moment: until the dungeon is
//!   new, whoever is inside is asked for every `ASK_EVERY`, and nobody comes in. What a chest
//!   holds is reported first, and a bind that is out at the hub is waited for, both `wait_s`
//!   at most. Who cannot be taken home (no hub, a home that is down or full, a client that
//!   does not follow its ticket) is stood at the entry of a new dungeon.
//! - **Who does nothing** (no key, no turn, no press) for `idle_s` is taken home alone.
//!
//! The rules are [`Raid`]'s, which knows no zone: it is asked what a moment asks for, and told
//! what happened. `Run` does it.

use std::collections::BTreeSet;

use gm_ai::director::OwedWash;
use gm_core::fixture::{FixtureIs, RaidDef, chest};
use gm_core::status::StatusSlot;
use gm_core::vocab::{ApplyStatus, StackRule, Status, StatusTarget};
use gm_words::raid as said;

use super::*;

/// How often whoever is still here at the raid's end is asked for at the hub again.
const ASK_EVERY: Duration = Duration::from_secs(5);
/// What the hub is told is left while everybody is being taken home: longer than the time
/// between two heartbeats, so that the way in stays shut until the zone says otherwise.
const SHUT_FOR: Duration = Duration::from_secs(10);

/// Who somebody is from one body to the next: the hub's character, or in a zone without a
/// hub a name.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Who {
    Character(CharacterId),
    Named(String),
}

impl Who {
    fn of(hub: Option<&HubJoin>, name: &str) -> Who {
        hub.map_or_else(
            || Who::Named(name.to_string()),
            |h| Who::Character(h.character),
        )
    }
}

/// A raider whose session ended without a travel.
#[derive(Default)]
struct Lost {
    party: Option<i64>,
    owed: OwedWash,
    venom: Option<StatusSlot>,
}

/// Whoever is being taken home: when he was first and last asked for, and whether he has been
/// told that the way did not open.
#[derive(Clone, Copy)]
struct Ask {
    first: Instant,
    last: Instant,
    told: bool,
}

/// Who is in the zone: bodies in person, and those another zone is about to claim.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Inside {
    here: usize,
    going: usize,
}

/// What the door says to somebody who comes in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Door {
    /// The dungeon is as the raid that is in it, or that is kept, has left it.
    Joins,
    /// It is made new for him first.
    New,
    /// Everybody is being taken home: not now.
    Shut,
}

/// What a moment asks of the zone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Due {
    /// Nobody is here and nobody's place is kept.
    New,
    /// The raid is nearly as old as it may be: it closes in so long.
    Ages(Duration),
    /// It is that old: the clock has just started.
    Old,
    /// The clock says so much is left, and it is time to say it.
    Closes(Duration),
    /// The clock is at its end: everybody is taken home.
    Home,
}

/// The raid of this zone's map; without a row of `raid.toml` it does nothing.
#[derive(Default)]
pub(super) struct Raid {
    def: Option<RaidDef>,
    /// When its first body came in; `None`: the dungeon is new and nobody has been in it.
    since: Option<Instant>,
    /// When everybody is taken home.
    closes: Option<Instant>,
    /// The seconds of `tell_s` still to be said, the longest last.
    tell: Vec<u16>,
    aged: bool,
    lost: BTreeMap<Who, Lost>,
    lost_at: Option<Instant>,
    /// Since when everybody is being taken home, and when the chests were last asked.
    home: Option<Instant>,
    settled: Option<Instant>,
    asks: BTreeMap<EntityId, Ask>,
    /// Who was told that he does nothing.
    dozes: BTreeSet<EntityId>,
    /// What those on their way to another zone owed, should the way not open.
    going: BTreeMap<EntityId, OwedWash>,
    /// What the hub was last told: that the way in is shut.
    shut: bool,
}

impl Raid {
    /// The raid of `map`; `empty`: how long a lost raider's place is kept, in place of the
    /// row's (`--raid-empty-secs`).
    pub(super) fn of(pack: &ContentPack, map: &str, empty: Option<u16>) -> Raid {
        let def = pack.raids.iter().find(|r| r.map == map).cloned();
        Raid {
            def: def.map(|def| RaidDef {
                empty_s: empty.unwrap_or(def.empty_s),
                ..def
            }),
            ..Raid::default()
        }
    }

    /// The dungeon was made new: nothing of the raid before is left. (What the hub was told is
    /// not the raid's: the next look puts it right.)
    fn renewed(&mut self) {
        *self = Raid {
            def: self.def.take(),
            shut: self.shut,
            ..Raid::default()
        };
    }

    /// Until when a lost raider's place is kept.
    fn kept_until(&self) -> Option<Instant> {
        let empty = Duration::from_secs(self.def.as_ref()?.empty_s.into());
        let until = self.lost_at? + empty;
        Some(self.closes.map_or(until, |at| at.min(until)))
    }

    /// Somebody comes in: `party`, the hub's, and who is in it.
    fn door(&self, who: &Who, party: Option<&PartyState>, inside: Inside, now: Instant) -> Door {
        if self.def.is_none() || self.since.is_none() {
            return Door::Joins;
        }
        if inside.here > 0 {
            let over = self.home.is_some() || self.closes.is_some_and(|at| now >= at);
            return if over { Door::Shut } else { Door::Joins };
        }
        // (Who is on his way out is no reason to stand in what he left.)
        let of_his = |(lost, l): (&Who, &Lost)| {
            lost == who
                || party.is_some_and(|p| {
                    l.party == Some(p.id)
                        || p.members.iter().any(|(id, _)| *lost == Who::Character(*id))
                })
        };
        let kept = self.kept_until().is_some_and(|until| now < until);
        if kept && self.lost.iter().any(of_his) {
            Door::Joins
        } else {
            Door::New
        }
    }

    /// Somebody is in; what he owed when he was lost, if he was.
    fn joined(&mut self, who: &Who, now: Instant) -> Option<Lost> {
        self.def.as_ref()?;
        self.since.get_or_insert(now);
        self.lost.remove(who)
    }

    /// A session ended without a travel.
    fn lost(&mut self, who: Who, lost: Lost, now: Instant) {
        if self.def.is_some() && self.since.is_some() {
            self.lost.insert(who, lost);
            self.lost_at = Some(now);
        }
    }

    /// An encounter was cleared: whether that starts the clock.
    fn cleared(&mut self, encounter: &str, now: Instant) -> bool {
        let ends = self.def.as_ref().is_some_and(|d| d.ends == encounter);
        ends && self.close(now)
    }

    fn close(&mut self, now: Instant) -> bool {
        let Some(def) = self.def.as_ref().filter(|_| self.closes.is_none()) else {
            return false;
        };
        self.closes = Some(now + Duration::from_secs(def.close_s.into()));
        self.tell = def.tell_s.clone();
        self.tell.retain(|s| *s < def.close_s);
        self.tell.sort_unstable();
        true
    }

    /// How long until everybody is taken home, while the clock runs.
    fn left(&self, now: Instant) -> Option<Duration> {
        Some(self.closes?.saturating_duration_since(now))
    }

    /// What this moment asks for.
    fn due(&mut self, inside: Inside, now: Instant) -> Option<Due> {
        let since = self.since?;
        let def = self.def.as_ref()?;
        let (longest, warn) = (def.longest_s, def.warn_s);
        if inside == Inside::default() {
            let kept = self.kept_until().is_some_and(|until| now < until);
            return (!kept).then_some(Due::New);
        }
        let Some(left) = self.left(now) else {
            if longest == 0 {
                return None;
            }
            let ends = since + Duration::from_secs(longest.into());
            if now >= ends {
                self.close(now);
                return Some(Due::Old);
            }
            let left = ends - now;
            if !self.aged && left <= Duration::from_secs(warn.into()) {
                self.aged = true;
                return Some(Due::Ages(left));
            }
            return None;
        };
        if left.is_zero() {
            return Some(Due::Home);
        }
        // Said once, however many of them a slow moment has gone past.
        let before = self.tell.len();
        self.tell
            .retain(|s| Duration::from_secs((*s).into()) < left);
        (self.tell.len() < before).then_some(Due::Closes(left))
    }

    /// Whether somebody is to be asked for at the hub now; noted when he is.
    fn ask(&mut self, id: EntityId, now: Instant) -> bool {
        let first = !self.asks.contains_key(&id);
        let ask = self.asks.entry(id).or_insert(Ask {
            first: now,
            last: now,
            told: false,
        });
        let due = first || now.duration_since(ask.last) >= ASK_EVERY;
        if due {
            ask.last = now;
        }
        due
    }

    /// Whether everybody of `here` has been asked for as long as the raid waits.
    fn in_vain(&self, here: &[EntityId], now: Instant) -> bool {
        let wait = self.wait();
        !here.is_empty()
            && here.iter().all(|id| {
                self.asks
                    .get(id)
                    .is_some_and(|a| now.duration_since(a.first) >= wait)
            })
    }

    fn wait(&self) -> Duration {
        Duration::from_secs(self.def.as_ref().map_or(0, |d| d.wait_s).into())
    }
}

/// Whose doing an event is, when it is a person's: what keeps him from being taken for one who
/// does nothing. (His frames are looked at one by one, `Session::plays`.)
fn doer(ev: &ClientEvent) -> Option<EntityId> {
    match ev {
        ClientEvent::Order { id, .. }
        | ClientEvent::Respec { id, .. }
        | ClientEvent::Gm { id, .. }
        | ClientEvent::Travel { id, .. }
        | ClientEvent::StallOpen { id }
        | ClientEvent::StallClose { id }
        | ClientEvent::StallBuy { id, .. }
        | ClientEvent::SmithBuy { id, .. }
        | ClientEvent::Infuse { id, .. }
        | ClientEvent::Shrine { id }
        | ClientEvent::Use { id, .. }
        | ClientEvent::Practice { id, .. }
        | ClientEvent::Altar { id }
        | ClientEvent::Bind { id, .. }
        | ClientEvent::Forge { id, .. }
        | ClientEvent::Wear { id, .. }
        | ClientEvent::Party { id, .. }
        | ClientEvent::Say { id, .. }
        | ClientEvent::TradeAsk { id, .. }
        | ClientEvent::Chat { id, .. }
        | ClientEvent::Report { id, .. } => Some(*id),
        _ => None,
    }
}

fn ms(d: Duration) -> u32 {
    d.as_millis().min(u32::MAX.into()) as u32
}

/// The same for a sentence, in whole seconds begun: a tick late is no `9.9 s`.
fn spoken(d: Duration) -> u32 {
    (d.as_millis().div_ceil(1000) * 1000).min(u32::MAX.into()) as u32
}

/// A body that leaves without a travel, as the raid keeps it (`Run::raid_leaver`).
pub(super) struct Leaver(Who, Lost);

impl Run {
    /// Before an event is handled: whose doing it is.
    pub(super) fn raid_heard(&mut self, ev: &ClientEvent) {
        if let Some(s) = doer(ev).and_then(|id| self.sessions.get_mut(&id)) {
            s.played_at = Instant::now();
        }
    }

    fn raid_going(&self, id: EntityId) -> bool {
        let slot = self.hub_slots.get(&id);
        slot.is_some_and(|slot| slot.ghost_since.is_some())
    }

    fn raid_inside(&self) -> Inside {
        let sessions = self.sessions.keys();
        Inside {
            here: sessions.filter(|id| !self.raid_going(**id)).count(),
            going: self
                .hub_slots
                .values()
                .filter(|slot| slot.ghost_since.is_some())
                .count(),
        }
    }

    /// `make_room`'s last question: the dungeon somebody comes into. It is made new for one
    /// who is not of the raid that is kept there; while everybody is taken home nobody comes
    /// in.
    pub(super) fn raid_door(&mut self, hub: Option<&HubJoin>, name: &str) -> Result<(), String> {
        let party = hub.and_then(|h| h.party.party.as_ref());
        let who = Who::of(hub, name);
        match self
            .raid
            .door(&who, party, self.raid_inside(), Instant::now())
        {
            Door::Joins => Ok(()),
            Door::Shut => Err(said::shut(&self.world.name)),
            Door::New => {
                info!(name, "somebody who is not of the raid: made new");
                self.renew();
                Ok(())
            }
        }
    }

    /// Somebody is in (after his welcome): the raid's clock begins with the first; one who was
    /// lost owes what he owed; the time that is left is told.
    pub(super) fn raid_joined(&mut self, id: EntityId) {
        let Some(name) = self.sessions.get(&id).map(|s| s.name.clone()) else {
            return;
        };
        let who = match self.hub_slots.get(&id) {
            Some(slot) => Who::Character(slot.character),
            None => Who::Named(name),
        };
        let now = Instant::now();
        let back = self.raid.joined(&who, now);
        if let Some(lost) = back {
            info!(
                entity = id,
                owes = !lost.owed.is_empty(),
                "a lost raider is back"
            );
            let waits = self.raid_missed(id, &lost.owed);
            if !lost.owed.is_empty() {
                self.director.owes_again(id, lost.owed);
            }
            if let Some(slot) = lost.venom {
                self.raid_poison(id, &slot);
            }
            if let (Some(stage), Some(s)) = (waits, self.sessions.get(&id)) {
                zone_line(s, said::missed(&stage));
            }
        }
        if let (Some(left), Some(def), Some(s)) =
            (self.raid.left(now), &self.raid.def, self.sessions.get(&id))
        {
            s.send_control(FromZone::Closing(Some(ms(left))));
            zone_line(s, said::closing(&def.map, &def.home, spoken(left)));
        }
    }

    /// The stage of a room that was won without somebody who still needs it (he was lost in
    /// its fight): nothing after it counts for him in this raid. By the stage's key.
    fn raid_missed(&self, id: EntityId, owed: &OwedWash) -> Option<String> {
        let journey = &self.hub_slots.get(&id)?.journey;
        if journey.bound || !owed.is_empty() {
            return None;
        }
        let to_do = |s: &&gm_core::build::StageDef| {
            self.pack.fought(s) && !journey.passed.contains(&s.trial)
        };
        let stage = self.pack.stages.iter().find(to_do)?;
        let trial = self.pack.trials.iter().find(|t| t.key == stage.trial)?;
        let all = &self.fixed.all;
        let won = (0..all.len()).any(|i| {
            all.is(i) == Some(FixtureIs::Chest)
                && all.placed()[i].encounter == trial.encounter
                && all.state(i) != Some(chest::GUARDED)
        });
        (trial.map == self.world.name && won).then(|| stage.key.clone())
    }

    /// The venom he left with is on the body he came back in, for as long as it had left.
    fn raid_poison(&mut self, id: EntityId, left: &StatusSlot) {
        let venom = ApplyStatus {
            status: Status::Venom,
            // (`raid_leaver` made it what was left.)
            duration: left.until,
            magnitude: left.magnitude,
            max_stacks: left.stacks.max(1),
            stacking: StackRule::Refresh,
            target: StatusTarget::Hit,
            dispellable: left.dispellable,
        };
        self.zone.apply_status(id, 0, &venom);
    }

    /// Somebody's session ends without a travel: what the raid would keep of him. Asked before
    /// his body and his slot go.
    pub(super) fn raid_leaver(&self, id: EntityId) -> Option<Leaver> {
        self.raid.def.as_ref()?;
        let (who, party) = match self.hub_slots.get(&id) {
            Some(slot) if slot.ghost_since.is_some() || slot.claimed_elsewhere => return None,
            Some(slot) => (
                Who::Character(slot.character),
                self.parties.of(slot.character).map(|p| p.id),
            ),
            None => (Who::Named(self.sessions.get(&id)?.name.clone()), None),
        };
        let venom = self.zone.player(id).and_then(|p| {
            let slot = *p.mover.statuses.get(Status::Venom)?;
            let until = gm_core::sim::tick_delta(slot.until, p.last_input_tick);
            Some(StatusSlot {
                until: until.max(1) as gm_core::tick::Tick,
                ..slot
            })
        });
        let owed = OwedWash::default();
        Some(Leaver(who, Lost { party, owed, venom }))
    }

    /// He is gone, and `owed` is what the director gave back of him.
    pub(super) fn raid_lost(&mut self, leaver: Option<Leaver>, owed: OwedWash) {
        let Some(Leaver(who, lost)) = leaver else {
            return;
        };
        // (The venom matters to a wash that is owed; else a new body is a clean one, as ever.)
        let venom = lost.venom.filter(|_| !owed.is_empty());
        self.raid.lost(
            who,
            Lost {
                owed,
                venom,
                ..lost
            },
            Instant::now(),
        );
    }

    /// He has his ticket to another zone; `owed` is what the director gave back of him.
    pub(super) fn raid_left(&mut self, id: EntityId, owed: OwedWash) {
        self.raid.dozes.remove(&id);
        if self.raid.def.is_some() && !owed.is_empty() {
            self.raid.going.insert(id, owed);
        }
    }

    /// The way did not open and he plays on here: the director knows him again.
    pub(super) fn raid_stays(&mut self, id: EntityId) {
        if let Some(slot) = self.hub_slots.get(&id) {
            self.director.set_passed(id, &slot.journey.passed);
        }
        if let Some(owed) = self.raid.going.remove(&id) {
            self.director.owes_again(id, owed);
        }
    }

    /// `DirectorEvent::Encounter { state: Cleared }`: the raid's last fight starts the clock.
    pub(super) fn raid_cleared(&mut self, encounter: &str) {
        let now = Instant::now();
        if !self.raid.cleared(encounter_base(encounter), now) {
            return;
        }
        let Some(def) = self.raid.def.clone() else {
            return;
        };
        let left = self.raid.left(now).unwrap_or_default();
        info!(encounter, ?left, "the raid is over: its clock runs");
        let stage = self.raid_stage(&def.ends);
        let line = said::over(&stage, &def.map, &def.home, spoken(left));
        self.raid_tell(left, &line);
    }

    /// The stage fought at an encounter of this map, by its key.
    fn raid_stage(&self, encounter: &str) -> String {
        let trial = self
            .pack
            .trials
            .iter()
            .filter(|t| t.map == self.world.name && t.encounter == encounter);
        let mut stages = trial.filter_map(|t| self.pack.stage_of(&t.key));
        let stage = stages.next().map(|(_, stage)| stage.key.clone());
        stage.unwrap_or_else(|| encounter.to_string())
    }

    /// Everybody is told what is left, and a line.
    fn raid_tell(&self, left: Duration, line: &str) {
        for s in self.sessions.values() {
            s.send_control(FromZone::Closing(Some(ms(left))));
            zone_line(s, line);
        }
    }

    /// Once a tick: what the moment asks of the raid; and the hub told when the way in opens
    /// or shuts.
    pub(super) fn step_raid(&mut self) {
        let Some(def) = self.raid.def.clone() else {
            return;
        };
        let now = Instant::now();
        match self.raid.due(self.raid_inside(), now) {
            None => {}
            Some(Due::New) => {
                info!("nobody is here: the dungeon is made new");
                self.renew();
            }
            Some(Due::Ages(left)) => {
                for s in self.sessions.values() {
                    zone_line(s, said::ages(&def.map, spoken(left)));
                }
            }
            Some(Due::Old) => {
                let left = self.raid.left(now).unwrap_or_default();
                info!(?left, "the raid is as old as it may be: its clock runs");
                let long = u32::from(def.longest_s) * 1000;
                let line = said::old(long, &def.map, &def.home, spoken(left));
                self.raid_tell(left, &line);
            }
            Some(Due::Closes(left)) => {
                self.raid_tell(left, &said::closes(&def.map, spoken(left)));
            }
            Some(Due::Home) => self.take_home(&def, now),
        }
        self.raid_idle(&def, now);
        self.raid_way_in(now);
    }

    /// The hub hears at once when the way in shuts and when it opens: it is shut while the
    /// clock runs and somebody is inside (START.md 5, "Doors": nobody waits for a kept place).
    fn raid_way_in(&mut self, now: Instant) {
        let left = self.raid.left(now).filter(|_| self.raid_inside().here > 0);
        if left.is_some() != self.raid.shut
            && let Some(link) = &self.cfg.hub
        {
            self.raid.shut = left.is_some();
            link.set_closing(left.map(|left| (left, SHUT_FOR)));
        }
    }

    /// The clock is at its end (and every tick from there until the dungeon is new): scenes
    /// end, chests give, and whoever is inside is asked for at the hub, a bind that is out
    /// first waited for.
    fn take_home(&mut self, def: &RaidDef, now: Instant) {
        let began = *self.raid.home.get_or_insert_with(|| {
            info!(home = %def.home, "the dungeon closes: everybody is taken home");
            now
        });
        // Whatever scene plays, now or begun by a press while they wait: what it gives is given,
        // and its cast is free to go.
        self.scenes_end_all();
        let waits = now.duration_since(began) < self.raid.wait();
        // What a chest still holds goes to the hub before anybody it owes does.
        let every = Duration::from_secs(1);
        if self
            .raid
            .settled
            .is_none_or(|at| now.duration_since(at) >= every)
        {
            self.raid.settled = Some(now);
            if self.settle_chests() && waits {
                return;
            }
        } else if self.fixed.reports_out() && waits {
            return;
        }
        let here: Vec<EntityId> = self.sessions.keys().copied().collect();
        let here: Vec<EntityId> = here
            .into_iter()
            .filter(|id| !self.raid_going(*id))
            .collect();
        if self.cfg.hub.is_none() || def.home == self.raid_zone() || self.raid.in_vain(&here, now) {
            info!(left = here.len(), "nobody takes them home: made new here");
            self.renew_around(&here);
            return;
        }
        for id in here {
            // The rite's answer is on its way (or a build's): it is finished or refused, and
            // never cut.
            let asked = self.hub_slots.get(&id).map(|slot| slot.character);
            if waits && asked.is_some_and(|c| self.build_asks.contains(&c)) {
                continue;
            }
            let first = !self.raid.asks.contains_key(&id);
            if !self.raid.ask(id, now) {
                continue;
            }
            if first && let Some(s) = self.sessions.get(&id) {
                zone_line(s, said::home(&def.map, &def.home, self.raid_rite(id, def)));
            }
            self.on_travel(id, def.home.clone());
        }
    }

    /// This zone's own name at the hub.
    fn raid_zone(&self) -> &str {
        self.cfg.hub.as_ref().map_or("", |link| link.zone.as_str())
    }

    /// Whether the Rite is what somebody has left to do: the raid's last stage is behind him
    /// and he is not bound.
    fn raid_rite(&self, id: EntityId, def: &RaidDef) -> bool {
        let last = |key: &String| {
            let trial = self.pack.trials.iter().find(|t| t.key == *key);
            trial.is_some_and(|t| t.map == def.map && t.encounter == def.ends)
        };
        self.hub_slots.get(&id).is_some_and(|slot| {
            let j = &slot.journey;
            !j.bound && j.passed.iter().any(last)
        })
    }

    /// `on_travel_result`'s question of a refusal: whether it is told. One who is taken home
    /// is told once that the way did not open, not at every ask.
    pub(super) fn raid_refusal_told(&mut self, id: EntityId) -> bool {
        let ask = self.raid.asks.get_mut(&id);
        ask.is_none_or(|ask| !std::mem::replace(&mut ask.told, true))
    }

    /// Whether somebody here plays; who does nothing for `idle_s` is told `warn_s` before, and
    /// taken home. (The dead can do nothing.)
    fn raid_idle(&mut self, def: &RaidDef, now: Instant) {
        if def.idle_s == 0
            || self.cfg.hub.is_none()
            || self.raid.home.is_some()
            || !self.scheduler.tick().is_multiple_of(self.rate.hz().into())
        {
            return;
        }
        let idle = Duration::from_secs(def.idle_s.into());
        let warn = Duration::from_secs(def.warn_s.into());
        let mut go: Vec<EntityId> = Vec::new();
        for (&id, s) in &mut self.sessions {
            let slot = self.hub_slots.get(&id);
            if slot.is_none_or(|slot| slot.ghost_since.is_some()) {
                continue;
            }
            if self.zone.player(id).is_none_or(|p| !p.alive) {
                s.played_at = now;
            }
            let left = idle.saturating_sub(now.duration_since(s.played_at));
            if left > warn {
                self.raid.dozes.remove(&id);
                self.raid.asks.remove(&id);
            } else if left.is_zero() {
                go.push(id);
            } else if self.raid.dozes.insert(id) {
                zone_line(s, said::idle_soon(&def.home, spoken(left)));
            }
        }
        for id in go {
            let first = !self.raid.asks.contains_key(&id);
            if !self.raid.ask(id, now) {
                continue;
            }
            if first && let Some(s) = self.sessions.get(&id) {
                info!(entity = id, name = %s.name, "does nothing: taken home");
                zone_line(s, said::idle(&def.home, ms(idle)));
            }
            self.on_travel(id, def.home.clone());
        }
    }

    /// What the altar says while the clock is at its end (`bind`: or so near it that a bind's
    /// answer might not come in time): `None`, nothing against it.
    pub(super) fn raid_at_the_altar(&self, bind: bool) -> Option<String> {
        let (def, now) = (self.raid.def.as_ref()?, Instant::now());
        let left = self.raid.left(now)?;
        if left.is_zero() {
            return Some(said::home(&def.map, &def.home, true));
        }
        (bind && left < self.cfg.build_patience).then(|| said::closes(&def.map, spoken(left)))
    }

    /// The dungeon made new: every encounter, chest and door as at the start, nothing thrown,
    /// nobody's fight remembered, and the raid that was here over.
    fn renew(&mut self) {
        // (A scene still playing would open its chest in the next raid.)
        self.scenes_end_all();
        // (Only a fight that was on has been thrown away: the rooms nobody fought in are told
        // and counted as nothing.)
        let posts = self.world.creature_posts.iter();
        let on: BTreeSet<String> = posts
            .map(|p| p.encounter.clone())
            .filter(|name| self.director.encounter_engaged(name))
            .collect();
        self.zone.clear_thrown();
        let before = self.director.events.len();
        self.director
            .renew(&mut self.zone, &fixtures::walled(&self.world, &self.fixed));
        let told = self.director.events.split_off(before);
        let real = |ev: &DirectorEvent| match ev {
            DirectorEvent::Encounter { name, .. } => on.contains(name),
            _ => true,
        };
        self.director.events.extend(told.into_iter().filter(real));
        self.renew_fixtures();
        self.left_fights.clear();
        self.early_presses.clear();
        self.raid.renewed();
    }

    /// The same around whoever is left: each stands at the entry, whole, his squad beside him,
    /// and his raid begins now.
    fn renew_around(&mut self, here: &[EntityId]) {
        self.renew();
        let place = self.world.name.clone();
        for &id in here {
            self.stand_at_the_entry(id);
            if let Some(s) = self.sessions.get_mut(&id) {
                s.played_at = Instant::now();
                s.send_control(FromZone::Closing(None));
                zone_line(s, said::new(&place));
            }
        }
        if !here.is_empty() {
            self.raid.since = Some(Instant::now());
        }
    }

    fn stand_at_the_entry(&mut self, id: EntityId) {
        let spawns = self.zone.spawns();
        let Some(entry) = spawns.get(id as usize % spawns.len().max(1)).copied() else {
            return;
        };
        let squad = self.director.squad(id).iter().map(|m| m.id);
        let bodies: Vec<EntityId> = std::iter::once(id).chain(squad).collect();
        for body in bodies {
            let world = fixtures::walled(&self.world, &self.fixed);
            let at = self.zone.spot_near(&world, entry.origin, Hull::Player);
            if self.zone.player(body).is_some_and(|p| p.alive) {
                self.zone.make_whole(body);
            } else {
                self.zone.revive(body, at, entry.yaw, true);
            }
            self.zone.put_at(body, at, entry.yaw);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ANA: Who = Who::Character(1);
    const BO: Who = Who::Character(2);
    const EMPTY: Inside = Inside { here: 0, going: 0 };
    const ONE: Inside = Inside { here: 1, going: 0 };
    const LEAVES: Inside = Inside { here: 0, going: 1 };

    fn raid() -> Raid {
        Raid {
            def: Some(RaidDef {
                map: "dungeon".into(),
                ends: "warden".into(),
                close_s: 180,
                tell_s: vec![60, 10],
                wait_s: 15,
                empty_s: 120,
                idle_s: 300,
                longest_s: 3600,
                warn_s: 60,
                home: "town".into(),
            }),
            ..Raid::default()
        }
    }

    fn at(began: Instant, secs: u64) -> Instant {
        began + Duration::from_secs(secs)
    }

    fn party(id: i64, members: &[CharacterId]) -> PartyState {
        PartyState {
            id,
            leader: members[0],
            members: members.iter().map(|c| (*c, format!("c{c}"))).collect(),
        }
    }

    fn lost_of(party: Option<i64>) -> Lost {
        Lost {
            party,
            ..Lost::default()
        }
    }

    /// Nobody was ever in it: nothing is due and anybody comes in. The last one travels out:
    /// new as soon as the other zone has him.
    #[tokio::test]
    async fn new_at_once_when_the_last_has_travelled_out() {
        let t0 = Instant::now();
        let mut r = raid();
        assert_eq!(r.due(EMPTY, t0), None);
        assert_eq!(r.door(&ANA, None, EMPTY, t0), Door::Joins);
        r.joined(&ANA, t0);
        assert_eq!(r.due(ONE, at(t0, 60)), None);
        assert_eq!(
            r.due(LEAVES, at(t0, 61)),
            None,
            "his body waits for a claim"
        );
        assert_eq!(r.due(EMPTY, at(t0, 62)), Some(Due::New));
        r.renewed();
        assert_eq!(r.due(EMPTY, at(t0, 63)), None, "once");
        // A stranger who comes while he is on his way out does not stand in what he left.
        r.joined(&ANA, at(t0, 70));
        assert_eq!(r.door(&BO, None, LEAVES, at(t0, 80)), Door::New);
        assert_eq!(r.door(&BO, None, ONE, at(t0, 80)), Door::Joins);
    }

    /// A dropped line: his place is kept 120 s from the last loss, for him, for one of his
    /// party (whichever of the two the hub still says), and for nobody else. A mate who then
    /// travels out does not end the raid under him.
    #[tokio::test]
    async fn a_lost_raiders_place_is_kept_for_him_and_his_party() {
        let t0 = Instant::now();
        let mut r = raid();
        r.joined(&ANA, t0);
        r.joined(&BO, t0);
        r.lost(ANA, lost_of(Some(7)), at(t0, 100));
        // The mate gives up and travels home at 150: she has until 220.
        assert_eq!(r.due(ONE, at(t0, 140)), None);
        assert_eq!(r.due(EMPTY, at(t0, 219)), None);
        for (who, of, joins) in [
            (&ANA, None, true),
            (&BO, Some(party(7, &[2, 3])), true),
            (&BO, Some(party(9, &[2, 1])), true),
            (&BO, Some(party(9, &[2, 3])), false),
            (&BO, None, false),
        ] {
            let door = r.door(who, of.as_ref(), EMPTY, at(t0, 200));
            let want = if joins { Door::Joins } else { Door::New };
            assert_eq!(door, want, "{who:?} of {of:?}");
        }
        assert_eq!(r.door(&ANA, None, EMPTY, at(t0, 220)), Door::New);
        assert_eq!(r.due(EMPTY, at(t0, 220)), Some(Due::New));
        // Back in time, she is of the raid again and nothing is kept of her.
        assert!(r.joined(&ANA, at(t0, 200)).is_some());
        assert!(r.joined(&ANA, at(t0, 200)).is_none());
        // One lost long ago holds nothing when the others leave.
        assert_eq!(r.due(EMPTY, at(t0, 900)), Some(Due::New));
    }

    /// The clock: once, by the raid's own last encounter; told at its marks, one word for the
    /// marks a slow moment has gone past; an empty dungeon is not kept past it.
    #[tokio::test]
    async fn the_clock_runs_once_and_is_told_at_its_marks() {
        let t0 = Instant::now();
        let mut r = raid();
        r.joined(&ANA, t0);
        assert!(!r.cleared("gate", at(t0, 10)));
        assert!(r.cleared("warden", at(t0, 100)));
        assert!(!r.cleared("warden", at(t0, 120)), "it runs already");
        assert_eq!(r.left(at(t0, 130)), Some(Duration::from_secs(150)));
        assert_eq!(r.due(ONE, at(t0, 219)), None);
        let minute = Duration::from_secs(60);
        assert_eq!(r.due(ONE, at(t0, 220)), Some(Due::Closes(minute)));
        assert_eq!(r.due(ONE, at(t0, 221)), None);
        assert_eq!(
            r.due(ONE, at(t0, 275)),
            Some(Due::Closes(Duration::from_secs(5)))
        );
        r.lost(ANA, lost_of(None), at(t0, 276));
        assert_eq!(r.door(&ANA, None, EMPTY, at(t0, 279)), Door::Joins);
        assert_eq!(r.due(EMPTY, at(t0, 279)), None);
        assert_eq!(r.due(EMPTY, at(t0, 280)), Some(Due::New));
        // Both marks behind it at once: one word.
        let mut slow = raid();
        slow.joined(&ANA, t0);
        slow.cleared("warden", t0);
        let left = Duration::from_secs(8);
        assert_eq!(slow.due(ONE, at(t0, 172)), Some(Due::Closes(left)));
        assert_eq!(slow.due(ONE, at(t0, 173)), None);
    }

    /// The end is a state: from there on it is due every moment somebody is inside, or on his
    /// way out; nobody comes in beside them; each is asked for every five seconds, and when
    /// the raid's patience with all of them is over it was in vain.
    #[tokio::test]
    async fn the_taking_home_lasts_until_the_dungeon_is_new() {
        let t0 = Instant::now();
        let mut r = raid();
        r.joined(&ANA, t0);
        r.cleared("warden", t0);
        r.tell.clear();
        for secs in [180, 181, 400] {
            assert_eq!(r.due(ONE, at(t0, secs)), Some(Due::Home));
            assert_eq!(r.due(LEAVES, at(t0, secs)), Some(Due::Home));
        }
        // A ticket from before the Warden fell; and once only bodies on their way are left.
        assert_eq!(r.door(&BO, None, ONE, at(t0, 180)), Door::Shut);
        assert_eq!(r.door(&ANA, None, ONE, at(t0, 180)), Door::Shut);
        assert_eq!(r.door(&BO, None, LEAVES, at(t0, 181)), Door::New);

        let asked: Vec<u64> = (180..=196).filter(|s| r.ask(10, at(t0, *s))).collect();
        assert_eq!(asked, [180, 185, 190, 195]);
        assert!(!r.in_vain(&[10], at(t0, 194)));
        assert!(r.in_vain(&[10], at(t0, 195)));
        // One whose rite was waited for has his own time.
        assert!(r.ask(11, at(t0, 195)));
        assert!(!r.in_vain(&[10, 11], at(t0, 200)));
        assert!(r.in_vain(&[10, 11], at(t0, 210)));
        assert!(!r.in_vain(&[], at(t0, 999)));
    }

    /// An hour: said a minute before, and then the clock runs as after the last fight.
    #[tokio::test]
    async fn a_raid_grows_old() {
        let t0 = Instant::now();
        let mut r = raid();
        r.joined(&ANA, t0);
        assert_eq!(r.due(ONE, at(t0, 3539)), None);
        let minute = Duration::from_secs(60);
        assert_eq!(r.due(ONE, at(t0, 3540)), Some(Due::Ages(minute)));
        assert_eq!(r.due(ONE, at(t0, 3541)), None);
        assert_eq!(r.due(ONE, at(t0, 3600)), Some(Due::Old));
        assert_eq!(r.left(at(t0, 3600)), Some(Duration::from_secs(180)));
        assert!(!r.cleared("warden", at(t0, 3700)), "his fall adds nothing");
        assert_eq!(r.due(ONE, at(t0, 3780)), Some(Due::Home));
    }

    /// A map without a row has no raid: nothing is kept, closed or made new.
    #[tokio::test]
    async fn a_map_without_a_raid_is_left_alone() {
        let t0 = Instant::now();
        let mut r = Raid::default();
        r.joined(&ANA, t0);
        r.lost(ANA, lost_of(None), t0);
        assert!(!r.cleared("warden", t0));
        assert_eq!(r.due(EMPTY, at(t0, 9999)), None);
        assert_eq!(r.door(&BO, None, EMPTY, at(t0, 9999)), Door::Joins);
    }
}
