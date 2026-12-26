//! The scenes' runner (docs/SCENES.md 4): the zone picks a cast, holds it, puts it on the
//! marks behind a short dark, fires the zone's beats and lets it go. One way in
//! ([`Run::scene_begin`]), one step a tick ([`Run::scenes_step`]).
//!
//! **The promise.** `scene_begin` refuses in a sentence and has then done nothing, or
//! begins; once begun, the fixture's change of state and the starter's gift each happen
//! exactly once, at their beat or when the scene is over, whatever ends it: its time,
//! nobody watching, danger, the zone's own cut, a cast that is gone.
//!
//! What a row is and the arithmetic of it (the frame, the seats, a role's stance and
//! facing at a time) is `gm_core::scene`, which the client's player runs too.

use std::collections::HashSet;

use gm_core::collide::Aabb;
use gm_core::scene::{
    About, BeatKind, CastRule, Ease, Ending, FLOOR, Frame, NO_MARK, OPEN_ROOM, Part, SceneDef,
    Seat, Squads, Stage, Start, seating, ticks,
};
use gm_core::sim::{Driver, anim, tick_delta};
use gm_core::tick::Tick;

use super::*;

/// What a scene is about, with what the runner needs of it.
pub(super) enum Anchor {
    /// A fixture of the map: its place among them, its frame (its origin on the floor, its
    /// yaw, its scale), the key of the room its party stands in (empty: the areas its
    /// origin lies in) and the named points of its model in its own frame.
    #[allow(dead_code)] // (The dungeon's packages build it: START.md 5, "Doors".)
    Fixture {
        index: u8,
        frame: Frame,
        room: String,
        points: Vec<(String, [f32; 3])>,
    },
    /// A thing a point stands before: an altar's stone, and the `gm_altar` one stands at.
    #[allow(dead_code)] // (The rite on scenes builds it.)
    Post { thing: Vec3, front: Vec3 },
    /// Somebody: he is held and posed as the cast is.
    Body(EntityId),
    /// A place and a facing.
    Point(Frame),
}

/// What a scene gives, done in the zone at its `gift` beat or when it is over: the cast as
/// it was picked is handed to it, since a body may have gone by then.
pub(super) type Gift = Box<dyn FnOnce(&mut Run, &Given) + Send + Sync>;

/// The cast as it was picked: the bodies and, where the hub knows them, their characters.
#[allow(dead_code)] // (Read by the gifts of the dungeon's packages and the rite's.)
pub(super) struct Given {
    pub trigger: (EntityId, Option<CharacterId>),
    /// The players of the cast, the trigger among them.
    pub players: Vec<(EntityId, Option<CharacterId>)>,
}

/// One ask for a scene.
pub(super) struct SceneAsk {
    /// The row's key.
    pub scene: String,
    pub anchor: Anchor,
    pub trigger: EntityId,
    /// What fills `{0}`, `{1}` of the row's sentences.
    pub words: Vec<String>,
    /// The model a `thing` without one shows, and the colour of an `ink = "given"`.
    pub thing: Option<String>,
    pub ink: Option<[f32; 3]>,
    /// A named set of the row's marks, for an anchor with little room.
    pub set: Option<String>,
    pub gift: Option<Gift>,
}

/// What makes an anchor busy, and what a character has seen a row at.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum AnchorKey {
    Fixture(u8),
    Body(EntityId),
    /// A place, to the unit.
    At([i32; 3]),
}

/// Who has had a row: a hub's character, or a body nobody keeps books on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Seen {
    Character(CharacterId),
    Body(EntityId),
}

/// The room a scene's cast stands in.
struct Room {
    boxes: Vec<(Vec3, Vec3)>,
    /// And within so far of this place (an anchor in no area; a row's `within`).
    near: Option<(Vec3, f32)>,
}

impl Room {
    fn holds(&self, feet: Vec3) -> bool {
        let boxed = self.boxes.is_empty()
            || self
                .boxes
                .iter()
                .any(|(lo, hi)| feet.cmpge(*lo).all() && feet.cmple(*hi).all());
        boxed
            && self
                .near
                .is_none_or(|(at, far)| (feet - at).truncate().length() <= far)
    }
}

/// A scene that is being played.
struct Playing {
    start: Start,
    /// The row that was asked for (the memory of who has seen what is by it), and the
    /// row that is played: its `again` where everybody has had the first.
    asked: usize,
    key: AnchorKey,
    staged: bool,
    put: bool,
    ends: Tick,
    /// The players who watch still.
    watchers: Vec<EntityId>,
    /// The players who were told of it.
    told: Vec<EntityId>,
    room: Room,
    /// The named points of the anchor fixture's model, in its frame.
    points: Vec<(String, [f32; 3])>,
    /// The one-shot beats of the zone's that have fired, by their place in the row.
    fired: Vec<usize>,
    gift: Option<Gift>,
    given: Given,
}

/// The scenes of a zone.
#[derive(Default)]
pub(super) struct Scenes {
    next: u16,
    playing: Vec<Playing>,
    /// Who has had which row at which anchor, for as long as the zone runs: the short row
    /// is played to a cast all of whose players have.
    seen: HashSet<(usize, AnchorKey, Seen)>,
    /// Bodies a scene was about, held a moment longer than their scene: until this tick.
    after: Vec<(EntityId, Tick)>,
    /// A fixture's change of state a scene asked for (index, state, ticks, ease): what the
    /// dungeon's fixtures take over (START.md 5, "Doors"); until they do it is kept here.
    pub(super) states: Vec<(u8, String, u32, Ease)>,
    /// What was told to whom, for the tests (a test's bodies have no connection).
    #[cfg(test)]
    pub(super) said: Vec<(EntityId, FromZone)>,
}

impl Run {
    fn tell(&mut self, to: EntityId, msg: FromZone) {
        #[cfg(test)]
        self.scenes.said.push((to, msg.clone()));
        if let Some(s) = self.sessions.get(&to) {
            s.send_control(msg);
        }
    }

    /// Whether a scene holds the body: what it asks of an altar or a fixture is refused.
    #[allow(dead_code)] // (Asked by the dungeon's `E` at a fixture: START.md 5.)
    pub(super) fn in_scene(&self, id: EntityId) -> bool {
        self.zone.player(id).is_some_and(|p| p.staged.is_some())
    }

    fn feet(p: &gm_core::sim::Player) -> Vec3 {
        p.mover.mv.origin + Vec3::Z * p.mover.mv.hull.mins().z
    }

    /// The room of an anchor: the areas of the key its fixture names, else those its
    /// origin lies in and every area of their keys; none: so far round it.
    fn room_of(&self, def: &SceneDef, origin: Vec3, named: &str) -> Room {
        let areas = &self.world.areas;
        let at = origin + Vec3::Z;
        let keys: Vec<&str> = match named {
            "" => areas
                .iter()
                .filter(|a| a.contains(at))
                .map(|a| a.key.as_str())
                .collect(),
            key => vec![key],
        };
        let boxes: Vec<(Vec3, Vec3)> = areas
            .iter()
            .filter(|a| keys.contains(&a.key.as_str()))
            .map(|a| (a.min, a.max))
            .collect();
        let near = match (boxes.is_empty(), def.within > 0.0) {
            (_, true) => Some((origin, def.within)),
            (true, false) => Some((origin, OPEN_ROOM)),
            (false, false) => None,
        };
        Room { boxes, near }
    }

    /// The frame of an anchor, what makes it busy, its room's key and its model's points.
    #[allow(clippy::type_complexity)]
    fn anchor_of(
        &self,
        anchor: &Anchor,
    ) -> Option<(Frame, AnchorKey, String, Vec<(String, [f32; 3])>)> {
        let at = |f: &Frame| AnchorKey::At(f.origin.map(|v| v.round() as i32));
        Some(match anchor {
            Anchor::Fixture {
                index,
                frame,
                room,
                points,
            } => (
                *frame,
                AnchorKey::Fixture(*index),
                room.clone(),
                points.clone(),
            ),
            Anchor::Post { thing, front } => {
                let frame = Frame::of_post(*thing, *front);
                (frame, at(&frame), String::new(), Vec::new())
            }
            Anchor::Body(id) => {
                let p = self.zone.player(*id).filter(|p| p.alive && !p.ghost)?;
                let frame = Frame::new(Self::feet(p), p.mover.yaw, 1.0);
                (frame, AnchorKey::Body(*id), String::new(), Vec::new())
            }
            Anchor::Point(frame) => (*frame, at(frame), String::new(), Vec::new()),
        })
    }

    /// The players a row's rule names, the trigger first, each with the companions he
    /// commands (none where the row's squads stay): whoever of them is alive, here in
    /// person, in no scene, and stands in the room.
    fn cast_of(
        &self,
        def: &SceneDef,
        trigger: EntityId,
        room: &Room,
    ) -> Vec<(EntityId, Vec<EntityId>)> {
        let fit = |p: &&gm_core::sim::Player| {
            p.alive && !p.ghost && p.staged.is_none() && room.holds(Self::feet(p))
        };
        let Some(first) = self.zone.player(trigger) else {
            return Vec::new();
        };
        let party = first.party;
        let mut players: Vec<EntityId> = vec![trigger];
        if def.cast == CastRule::Party {
            let mates = self.zone.players().filter(fit).filter(|p| {
                p.id != trigger
                    && p.party == party
                    && p.driver == Driver::Client
                    && p.commander == 0
            });
            players.extend(mates.map(|p| p.id));
        }
        let squad = |of: EntityId| -> Vec<EntityId> {
            if def.squads == Squads::Stay || def.stage == Stage::None {
                return Vec::new();
            }
            let mine = self
                .zone
                .players()
                .filter(fit)
                .filter(|p| p.commander == of);
            mine.map(|p| p.id).collect()
        };
        players.into_iter().map(|id| (id, squad(id))).collect()
    }

    /// Why a scene cannot begin for this cast now, in the zone's words: one of them is in
    /// a fight, or a fight goes on in the room. A status that ticks is no fight.
    fn not_calm(&self, def: &SceneDef, cast: &[EntityId], room: &Room) -> Option<&'static str> {
        let now = self.zone.tick;
        let calm = ticks(def.calm, self.rate);
        let struck = |p: &gm_core::sim::Player| p.struck_within(now, calm);
        for id in cast {
            let p = self.zone.player(*id)?;
            if struck(p) {
                return Some(w(W::SaidNotInFightText));
            }
            if p.driver == Driver::Client && self.director.engaged(*id) {
                return Some(w(W::SaidBuildFightGoesOnText));
            }
        }
        let fights_here = self
            .zone
            .players()
            .any(|p| p.alive && !cast.contains(&p.id) && struck(p) && room.holds(Self::feet(p)));
        fights_here.then_some(w(W::SaidSceneFightNearText))
    }

    /// Where a body can stand at a place of the frame's floor: on the floor within a step
    /// of it, in sight of the anchor, and where nobody who is not of the cast stands.
    fn standable(&self, frame: &Frame, at: Vec3, cast: &[EntityId]) -> Option<Vec3> {
        let world = self.world.collision();
        let up = -Hull::Player.mins().z;
        let top = at + Vec3::Z * (up + FLOOR);
        let down = world.trace(Hull::Player, top, top - Vec3::Z * (2.0 * FLOOR));
        if down.start_solid || down.fraction >= 1.0 {
            return None;
        }
        let origin = down.end;
        let eye = frame.origin() + Vec3::Z * (up + 8.0);
        if world
            .trace(Hull::Point, eye, origin + Vec3::Z * 8.0)
            .fraction
            < 1.0
        {
            return None;
        }
        let here = Aabb::around(origin, Hull::Player);
        let taken = self
            .zone
            .players()
            .any(|p| p.alive && !cast.contains(&p.id) && p.aabb().overlaps(&here));
        (!taken).then_some(origin)
    }

    /// The seats of a cast: each body on the mark or the squad's place the row gives it
    /// here, or where it stands when none is left for it.
    fn seats(
        &self,
        def: &SceneDef,
        set: u8,
        frame: &Frame,
        players: &[(EntityId, Vec<EntityId>)],
    ) -> Vec<Seat> {
        let marks = def.set_at(set);
        let cast: Vec<EntityId> = players
            .iter()
            .flat_map(|(id, squad)| std::iter::once(*id).chain(squad.iter().copied()))
            .collect();
        let place = |mark: u8, slot: u8| {
            let (at, yaw) = def.seat(marks, frame, mark, slot)?;
            Some((self.standable(frame, at, &cast)?, yaw))
        };
        let free = |mark: u8, slot: u8| place(mark, slot).is_some();
        let seated = seating(marks, players, &free);
        let seat = |(id, part, on): (EntityId, Part, Option<(u8, u8)>)| {
            let p = self.zone.player(id)?;
            let kept = (NO_MARK, 0, p.mover.mv.origin, p.mover.yaw);
            let (mark, slot, at, yaw) = match on.and_then(|(m, s)| Some((m, s, place(m, s)?))) {
                Some((mark, slot, (at, yaw))) => (mark, slot, at, yaw),
                None => kept,
            };
            Some(Seat {
                id,
                part,
                mark,
                slot,
                at: at.into(),
                yaw,
            })
        };
        seated.into_iter().filter_map(seat).collect()
    }

    /// The set of a row's marks for an anchor that names none. A set seats a party here
    /// when its opener's mark and at least five of its marks can be stood on (a mark that
    /// cannot is passed over when the cast is seated). The row's own, if it does; else, of
    /// its named sets that do, the one with the most marks to stand on (the first by name
    /// on a tie); none of them: the row's own.
    fn set_for(&self, def: &SceneDef, frame: &Frame, cast: &[EntityId]) -> u8 {
        let standing = |set: &gm_core::scene::MarkSet| -> Option<usize> {
            let stands = |mark: u8| {
                let at = def.seat(set, frame, mark, 0);
                at.is_some_and(|(at, _)| self.standable(frame, at, cast).is_some())
            };
            let all = (0..set.marks.len() as u8).filter(|m| stands(*m)).count();
            let enough = all >= set.marks.len().min(gm_core::scene::MAX_PLAYERS);
            (stands(0) && enough).then_some(all)
        };
        if def.sets.first().is_some_and(|own| standing(own).is_some()) {
            return 0;
        }
        let named = def.sets.iter().enumerate().skip(1);
        let seating = named.filter_map(|(n, set)| Some((standing(set)?, std::cmp::Reverse(n))));
        seating.max().map_or(0, |(_, n)| n.0 as u8)
    }

    /// The row to play: the one asked for, or its `again` when every player of the cast
    /// has had it at this anchor.
    fn row_for(&self, asked: usize, key: AnchorKey, players: &[EntityId]) -> usize {
        let Some(again) = self.pack.scenes[asked].again else {
            return asked;
        };
        let all = players
            .iter()
            .all(|id| self.scenes.seen.contains(&(asked, key, self.seen_as(*id))));
        match all && (again as usize) < self.pack.scenes.len() {
            true => again as usize,
            false => asked,
        }
    }

    fn seen_as(&self, id: EntityId) -> Seen {
        match self.hub_slots.get(&id) {
            Some(slot) => Seen::Character(slot.character),
            None => Seen::Body(id),
        }
    }

    /// A scene is asked for (docs/SCENES.md 4.1). `Err`: a sentence for whoever asked, and
    /// nothing has happened. `Ok`: it plays, and what it gives is given whatever ends it.
    pub(super) fn scene_begin(&mut self, ask: SceneAsk) -> Result<u16, &'static str> {
        let not_now = w(W::SaidNotNowText);
        let pack = self.pack.clone();
        let asked = pack.scenes.iter().position(|s| s.key == ask.scene);
        let asked = asked.ok_or(not_now)?;
        let first = &pack.scenes[asked];
        let trigger = self.zone.player(ask.trigger).ok_or(not_now)?;
        if !trigger.alive || trigger.ghost || trigger.staged.is_some() {
            return Err(not_now);
        }
        let (frame, key, room, points) = self.anchor_of(&ask.anchor).ok_or(not_now)?;
        let stages = first.stage == Stage::Marks;
        if stages && self.scenes.playing.iter().any(|p| p.staged && p.key == key) {
            return Err(w(W::SaidSceneBusyText));
        }
        let room = self.room_of(first, frame.origin(), &room);
        let players = self.cast_of(first, ask.trigger, &room);
        let humans: Vec<EntityId> = players.iter().map(|p| p.0).collect();
        let mut cast: Vec<EntityId> = players
            .iter()
            .flat_map(|(id, squad)| std::iter::once(*id).chain(squad.iter().copied()))
            .collect();
        let body = match (&ask.anchor, first.about) {
            (Anchor::Body(id), About::Body) => Some(*id),
            _ => None,
        };
        if stages {
            cast.extend(body);
            if let Some(why) = self.not_calm(first, &cast, &room) {
                return Err(why);
            }
        }
        let row = self.row_for(asked, key, &humans);
        let def = &pack.scenes[row];
        let set = match ask.set.as_deref() {
            Some(name) => def.set(name).0,
            None => self.set_for(def, &frame, &cast),
        };
        let now = self.zone.tick;
        let t0 = now.wrapping_add(ticks(def.lead, self.rate));
        let seats = match stages {
            true => self.seats(def, set, &frame, &players),
            false => Vec::new(),
        };
        let character = |id: EntityId| (id, self.hub_slots.get(&id).map(|s| s.character));
        let given = Given {
            trigger: character(ask.trigger),
            players: humans.iter().copied().map(character).collect(),
        };
        let element = trigger.sheet.build.aspects.iter().next();
        self.scenes.next = self.scenes.next.wrapping_add(1);
        let start = Start {
            id: self.scenes.next,
            row: row as u16,
            set,
            t0,
            frame,
            fixture: match key {
                AnchorKey::Fixture(index) => Some(index),
                _ => None,
            },
            body,
            cast: seats,
            words: ask.words,
            thing: ask.thing.unwrap_or_default(),
            ink: element.map_or(u8::MAX, |e| e as u8),
            given: ask.ink,
        };
        // From here on it plays.
        if stages {
            self.hold(&cast);
        }
        for id in &humans {
            self.tell(*id, FromZone::Scene(start.clone()));
        }
        info!(
            scene = %def.key, id = start.id, cast = start.cast.len(), players = humans.len(),
            ?key, "a scene begins"
        );
        let id = start.id;
        self.scenes.playing.push(Playing {
            ends: t0.wrapping_add(ticks(def.lasts, self.rate)),
            start,
            asked,
            key,
            staged: stages,
            put: !stages,
            watchers: humans.clone(),
            told: humans,
            room,
            points,
            fired: Vec::new(),
            gift: ask.gift,
            given,
        });
        Ok(id)
    }

    /// The cast is held where it stands: whatever a body was in the middle of ends, and a
    /// press of its own that waited for its steps is dropped.
    fn hold(&mut self, cast: &[EntityId]) {
        for id in cast {
            self.zone.stage(self.world.collision(), *id, anim::IDLE);
        }
        self.early_presses.retain(|(id, _), _| !cast.contains(id));
    }

    /// A player leaves the watching: his eye is his own again; his body keeps its mark
    /// until the scene is over. When nobody watches any more, it is.
    pub(super) fn scene_leave(&mut self, id: EntityId, scene: u16) {
        for p in &mut self.scenes.playing {
            if p.start.id == scene {
                p.watchers.retain(|w| *w != id);
            }
        }
    }

    /// Every scene is over now (the dungeon closes, is made new, the zone stops): what
    /// each gives is given.
    #[allow(dead_code)] // (The dungeon's clock calls it: START.md 5.)
    pub(super) fn scenes_end_all(&mut self) {
        while let Some(playing) = self.scenes.playing.pop() {
            self.scene_over(playing, Ending::Cut);
        }
    }

    /// Once a tick, when the bodies have moved and the minds have thought: the cast is
    /// put on its marks at the staging, posed and turned by the row, the zone's beats
    /// fire, and what ends a scene ends it.
    pub(super) fn scenes_step(&mut self, events: &[ZoneEvent]) {
        let now = self.zone.tick;
        // A body a scene was about is let go a moment after its scene.
        for (id, until) in std::mem::take(&mut self.scenes.after) {
            if tick_delta(now, until) >= 0 {
                self.zone.unstage(id);
            } else {
                self.scenes.after.push((id, until));
            }
        }
        let ids: Vec<u16> = self.scenes.playing.iter().map(|p| p.start.id).collect();
        for id in ids {
            let at = |scenes: &Scenes| scenes.playing.iter().position(|p| p.start.id == id);
            let Some(n) = at(&self.scenes) else {
                continue;
            };
            if let Some(why) = self.scene_tick(n, events)
                && let Some(n) = at(&self.scenes)
            {
                let playing = self.scenes.playing.remove(n);
                self.scene_over(playing, why);
            }
        }
    }

    /// One scene's tick; `Some`: it is over, and why.
    fn scene_tick(&mut self, n: usize, events: &[ZoneEvent]) -> Option<Ending> {
        let now = self.zone.tick;
        let pack = self.pack.clone();
        let playing = &mut self.scenes.playing[n];
        // (A row that is no longer in the pack: nobody is left held for it.)
        let Some(def) = pack.scenes.get(playing.start.row as usize) else {
            return Some(Ending::Cut);
        };
        // Who is gone is out of it: a body that left, fell, or is on its way elsewhere.
        let zone = &self.zone;
        let here = |id: EntityId| zone.player(id).is_some_and(|p| p.alive && !p.ghost);
        let gone: Vec<EntityId> = playing
            .start
            .cast
            .iter()
            .map(|s| s.id)
            .filter(|id| !here(*id))
            .collect();
        playing.start.cast.retain(|s| !gone.contains(&s.id));
        playing.watchers.retain(|id| here(*id));
        for id in gone {
            self.zone.unstage(id);
        }
        let playing = &mut self.scenes.playing[n];
        let cast: Vec<EntityId> = playing.start.cast.iter().map(|s| s.id).collect();
        let in_it = |id: &EntityId| cast.contains(id) || playing.start.body == Some(*id);
        let spared = events
            .iter()
            .any(|e| matches!(e, ZoneEvent::Spared { target, .. } if in_it(target)));
        let fight_came = playing.staged
            && self.zone.players().any(|p| {
                p.alive
                    && !in_it(&p.id)
                    && p.struck_at == Some(now)
                    && playing.room.holds(Self::feet(p))
            });
        if spared || fight_came {
            return Some(Ending::Danger);
        }
        if playing.staged && cast.is_empty() {
            return Some(Ending::Empty);
        }
        if playing.watchers.is_empty() {
            return Some(Ending::AllLeft);
        }
        let since = tick_delta(now, playing.start.t0);
        if since < 0 {
            return None;
        }
        if !playing.put {
            playing.put = true;
            for seat in playing.start.cast.iter().filter(|s| s.mark != NO_MARK) {
                self.zone.put_at(seat.id, seat.at.into(), seat.yaw);
            }
        }
        let t = since as f32 * self.rate.dt();
        let id = playing.start.id;
        let playing = &self.scenes.playing[n];
        if playing.staged {
            let points = &playing.points;
            let of = |name: &str| points.iter().find(|(n, _)| n == name).map(|(_, at)| *at);
            for seat in &playing.start.cast {
                self.zone.pose(seat.id, def.stance(seat.part, t));
                let (_, yaw) = def.place_at(&playing.start, seat, t, &of);
                let turned = self.zone.player(seat.id).map(|p| p.mover.yaw);
                if turned.is_some_and(|was| (was - yaw).abs() > 0.01) {
                    self.zone.turn(seat.id, yaw);
                }
            }
            if let Some(body) = playing.start.body {
                self.zone.pose(body, def.stance_of_anchor(t));
            }
        }
        let due: Vec<usize> = def
            .zone_beats()
            .filter(|(i, b)| !playing.fired.contains(i) && since as u32 >= ticks(b.at, self.rate))
            .map(|(i, _)| i)
            .collect();
        for beat in due {
            // (A gift may have begun another scene: this one is found again by its number.)
            let n = self.scenes.playing.iter().position(|p| p.start.id == id)?;
            self.scene_fire(n, def, beat);
        }
        let playing = self.scenes.playing.iter().find(|p| p.start.id == id)?;
        (tick_delta(now, playing.ends) >= 0).then_some(Ending::Done)
    }

    /// A one-shot beat of the zone's: a fixture's change of state, the gift. (A pose and a
    /// facing are read from the row every tick: they need no firing.)
    fn scene_fire(&mut self, n: usize, def: &SceneDef, beat: usize) {
        self.scenes.playing[n].fired.push(beat);
        match &def.beats[beat].kind {
            BeatKind::State { state, secs, ease } => {
                if let Some(index) = self.scenes.playing[n].start.fixture {
                    self.fixture_state(index, state, ticks(*secs, self.rate), *ease);
                }
            }
            BeatKind::Gift => {
                if let Some(gift) = self.scenes.playing[n].gift.take() {
                    // (The scene is taken out while its gift runs: a gift may ask for
                    // another scene. It does not end scenes: that is a tick's own word.)
                    let playing = self.scenes.playing.remove(n);
                    gift(self, &playing.given);
                    self.scenes
                        .playing
                        .insert(n.min(self.scenes.playing.len()), playing);
                }
            }
            _ => {}
        }
    }

    /// The scene is over: what of the zone's beats has not fired fires now, in the row's
    /// order; every body is free where it stands; its players are told; who was in it has
    /// had the row at this anchor.
    fn scene_over(&mut self, mut playing: Playing, why: Ending) {
        let pack = self.pack.clone();
        if let Some(def) = pack.scenes.get(playing.start.row as usize) {
            let left: Vec<usize> = def
                .zone_beats()
                .map(|(i, _)| i)
                .filter(|i| !playing.fired.contains(i))
                .collect();
            for beat in left {
                match &def.beats[beat].kind {
                    BeatKind::State { state, secs, ease } => {
                        if let Some(index) = playing.start.fixture {
                            self.fixture_state(index, state, ticks(*secs, self.rate), *ease);
                        }
                    }
                    BeatKind::Gift => {
                        if let Some(gift) = playing.gift.take() {
                            gift(self, &playing.given);
                        }
                    }
                    _ => {}
                }
            }
            if let Some(body) = playing.start.body.filter(|_| playing.staged) {
                self.zone.pose(body, anim::IDLE);
                let until = self
                    .zone
                    .tick
                    .wrapping_add(ticks(def.anchor_after, self.rate));
                self.scenes.after.push((body, until));
            }
            info!(scene = %def.key, id = playing.start.id, ?why, "a scene is over");
        }
        for seat in &playing.start.cast {
            self.zone.unstage(seat.id);
        }
        for (id, _) in &playing.given.players {
            let seen = self.seen_as(*id);
            self.scenes.seen.insert((playing.asked, playing.key, seen));
        }
        let id = playing.start.id;
        for to in playing.told {
            self.tell(to, FromZone::SceneEnd { id, why });
        }
    }

    /// A scene's `state` beat: the anchor fixture goes to that state of its kind, its
    /// parts moving there over so many ticks (START.md 5, "Doors": `Run::fixture_set`, which
    /// tells everybody; a door is a wall until that motion is over). What was asked is kept
    /// as well, for the scenes' own tests.
    fn fixture_state(&mut self, index: u8, state: &str, over: u32, ease: Ease) {
        info!(fixture = index, state, over, "a scene moves a fixture");
        let fixture = index as usize;
        if let Some(to) = self.fixed.all.is(fixture).and_then(|is| is.state(state)) {
            let motion = gm_core::fixture::Motion {
                ticks: over.min(u16::MAX as u32) as u16,
                ease,
            };
            self.fixture_set(fixture, to, motion);
        }
        self.scenes
            .states
            .push((index, state.to_string(), over, ease));
    }

    /// A game master's word `scene KEY` (docs/SCENES.md 8.1): the row is played before
    /// his own body, with whoever its cast's rule names; a row about a body, about the
    /// nearest other body in reach.
    pub(super) fn gm_scene(&mut self, id: EntityId, key: &str) -> Result<(), String> {
        let def = self.pack.scenes.iter().find(|s| s.key == key);
        let about = def.ok_or(format!("no scene {key}"))?.about;
        let me = self.zone.player(id).ok_or("no body")?;
        let (at, yaw) = (Self::feet(me), me.mover.yaw);
        let anchor = if about == About::Body {
            let near = |p: &&gm_core::sim::Player| {
                p.id != id && p.alive && (Self::feet(p) - at).length() <= OPEN_ROOM
            };
            let far = |p: &gm_core::sim::Player| (Self::feet(p) - at).length();
            let others = self.zone.players().filter(near);
            let nearest = others.min_by(|a, b| far(a).total_cmp(&far(b)));
            Anchor::Body(nearest.ok_or("nobody is near")?.id)
        } else {
            let (ahead, _) = gm_core::movement::yaw_vectors(yaw);
            Anchor::Point(Frame::new(at + ahead * 64.0, yaw + 180.0, 1.0))
        };
        let name = self.sessions.get(&id).map(|s| s.name.clone());
        let ask = SceneAsk {
            scene: key.to_string(),
            anchor,
            trigger: id,
            words: name.into_iter().collect(),
            thing: None,
            ink: None,
            set: None,
            gift: None,
        };
        self.scene_begin(ask).map(|_| ()).map_err(str::to_string)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc as Shared;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;
    use crate::zone::practice::tests::{a_yard, a_yard_at};
    use gm_core::scene::{Beat, Face, Mark, MarkSet, Others, Place, Role, Spot};
    use gm_core::vocab::Mode;

    /// The tests' anchor: north of the test room's low wall, looking north, between its
    /// two pillars. A rank of five 46 before it and a file of three behind each fit the
    /// room's free floor (docs/SCENES.md 8.3).
    const AT: Vec3 = Vec3::new(-16.0, 10.0, 0.0);
    const YAW: f32 = 90.0;
    const REST: f32 = 24.0;

    fn frame() -> Frame {
        Frame::new(AT, YAW, 1.0)
    }

    fn beat(at: f32, kind: BeatKind) -> Beat {
        Beat { at, kind }
    }

    /// A row of the tests' own: the opener kneels from 0.1 to 1.1, the others turn the
    /// frame's way at 0.5, the fixture opens at 0.6, the gift is at 1.0, and it lasts 2.
    fn bow() -> SceneDef {
        let mark = |y: f32| Mark {
            at: [46.0, y],
            face: Face::Degrees(180.0),
        };
        SceneDef {
            key: "bow".into(),
            about: About::Fixture,
            lasts: 2.0,
            calm: 2.0,
            sets: vec![MarkSet {
                name: String::new(),
                marks: [0.0, 32.0, -32.0, 64.0, -64.0].map(mark).to_vec(),
                squad: vec![[-40.0, 0.0], [-80.0, 0.0], [-116.0, 0.0]],
            }],
            beats: vec![
                beat(
                    0.1,
                    BeatKind::Pose {
                        who: Role::Opener,
                        stance: anim::KNEEL,
                        clip: String::new(),
                        secs: 1.0,
                    },
                ),
                beat(
                    0.5,
                    BeatKind::Face {
                        who: Role::Others,
                        to: Place::at(Spot::Anchor),
                        on: true,
                    },
                ),
                beat(
                    0.6,
                    BeatKind::State {
                        state: "open".into(),
                        secs: 0.4,
                        ease: Ease::Back,
                    },
                ),
                beat(1.0, BeatKind::Gift),
            ],
            ..SceneDef::default()
        }
    }

    /// The yard with the tests' rows, its sparring master out of the way, and a party:
    /// `players` in all, each with `squad` companions, standing about the room.
    fn party(rate: TickRate, players: usize, squad: usize) -> (Run, Vec<EntityId>, Vec<EntityId>) {
        let (mut run, first) = a_yard_at(rate, true, "soldier", Mode::Action, "sword");
        let pack = Arc::make_mut(&mut run.pack);
        let short = SceneDef {
            key: "bow_again".into(),
            lasts: 1.0,
            beats: vec![beat(0.5, BeatKind::Gift)],
            ..bow()
        };
        let whole = SceneDef {
            again: Some(pack.scenes.len() as u16 + 1),
            ..bow()
        };
        pack.scenes.extend([whole, short]);
        let (master, _) = run.director.creatures_of(&run.zone, "yard#2")[0];
        run.zone.player_mut(master).unwrap().mover.mv.origin = Vec3::new(232.0, 168.0, REST);
        let me = run.zone.player(first).unwrap();
        let (build, sheet, group) = (me.sheet.build.clone(), me.sheet.clone(), me.party);
        let mut humans = vec![first];
        for n in 1..players {
            let at = Vec3::new(-220.0, -140.0 + 44.0 * n as f32, REST);
            let id = run.zone.add_player_at(build.clone(), 1, at, 0.0);
            run.zone.set_party(id, group);
            humans.push(id);
        }
        let mut minds = Vec::new();
        for (n, commander) in humans.iter().enumerate() {
            for k in 0..squad {
                let at = Vec3::new(130.0 + 40.0 * k as f32, -30.0 + 40.0 * n as f32, REST);
                let id = run.zone.add_body(sheet.clone(), at, 0.0, Driver::Mind);
                run.zone.set_commander(id, *commander);
                run.zone.set_party(id, group);
                minds.push(id);
            }
        }
        (run, humans, minds)
    }

    fn step(run: &mut Run) {
        run.zone.step(run.world.collision());
        let events: Vec<ZoneEvent> = run.zone.events.drain(..).collect();
        run.scenes_step(&events);
    }

    fn steps(run: &mut Run, secs: f32) {
        for _ in 0..ticks(secs, run.rate) {
            step(run);
        }
    }

    /// An ask for the tests' row at the tests' anchor as a fixture, with a gift that counts.
    fn ask(trigger: EntityId, given: &Shared<AtomicUsize>) -> SceneAsk {
        let given = given.clone();
        SceneAsk {
            scene: "bow".into(),
            anchor: Anchor::Fixture {
                index: 3,
                frame: frame(),
                room: String::new(),
                points: Vec::new(),
            },
            trigger,
            words: vec!["The Hall's key".into()],
            thing: Some("key_brass".into()),
            ink: None,
            set: None,
            gift: Some(Box::new(move |_, _| {
                given.fetch_add(1, Ordering::SeqCst);
            })),
        }
    }

    fn at(run: &Run, id: EntityId) -> Vec3 {
        run.zone.player(id).unwrap().mover.mv.origin
    }

    fn held(run: &Run, id: EntityId) -> bool {
        run.zone.player(id).unwrap().staged.is_some()
    }

    fn ended(run: &Run) -> Vec<(EntityId, Ending)> {
        let over = |(to, msg): &(EntityId, FromZone)| match msg {
            FromZone::SceneEnd { why, .. } => Some((*to, *why)),
            _ => None,
        };
        run.scenes.said.iter().filter_map(over).collect()
    }

    /// A cast of one, two, five and twenty: held from the call, put on the marks at the
    /// staging, posed and turned by the row, the fixture moved and the gift given at their
    /// beats, and free where the scene left it when its time is up.
    #[tokio::test]
    async fn a_scene_holds_its_cast_puts_it_on_the_marks_and_lets_it_go() {
        for (players, squad) in [(1, 0), (2, 0), (5, 0), (1, 3), (5, 3)] {
            let (mut run, humans, minds) = party(TickRate::COMBAT, players, squad);
            let all: Vec<EntityId> = humans.iter().chain(&minds).copied().collect();
            let given = Shared::new(AtomicUsize::new(0));
            let id = run.scene_begin(ask(humans[0], &given)).unwrap();
            // (Held, a body that hung in the air stands on the ground under it.)
            let before: Vec<Vec3> = all.iter().map(|id| at(&run, *id)).collect();
            // The call: everybody is held where he stands; the players are told.
            assert!(all.iter().all(|id| held(&run, *id)), "{players}+{squad}");
            let told: Vec<EntityId> = run.scenes.said.iter().map(|s| s.0).collect();
            assert_eq!(told, humans, "the players are told, and nobody else");
            let FromZone::Scene(start) = run.scenes.said[0].1.clone() else {
                panic!("a scene is told as `Scene`");
            };
            assert_eq!(
                (start.id, start.fixture, start.cast.len()),
                (id, Some(3), all.len())
            );
            assert_eq!(start.t0, run.zone.tick + ticks(0.25, run.rate));
            assert_eq!(start.words, ["The Hall's key"]);
            assert_eq!(start.thing, "key_brass");
            // Until the staging nobody is moved.
            steps(&mut run, 0.2);
            let now: Vec<Vec3> = all.iter().map(|id| at(&run, *id)).collect();
            assert_eq!(now, before);
            // The staging: everybody on his seat, facing as it says, and marked as put.
            steps(&mut run, 0.1);
            for seat in &start.cast {
                let p = run.zone.player(seat.id).unwrap();
                assert_ne!(seat.mark, NO_MARK, "the room seats all {}", all.len());
                assert_eq!(p.mover.mv.origin, Vec3::from(seat.at));
                assert!(p.placed && (p.mover.yaw - 270.0).abs() < 0.01);
            }
            // The opener stands 46 before the anchor; with companions and marks to spare
            // they stand beside him, not behind him.
            let opener = &start.cast[0];
            assert_eq!(
                (opener.part, opener.mark, opener.slot),
                (Part::Opener, 0, 0)
            );
            assert!((Vec3::from(opener.at) - Vec3::new(-16.0, 56.0, REST)).length() < 0.6);
            if (players, squad) == (1, 3) {
                let seats: Vec<(u8, u8)> = start.cast.iter().map(|s| (s.mark, s.slot)).collect();
                assert_eq!(seats, [(0, 0), (1, 0), (2, 0), (3, 0)]);
            }
            if (players, squad) == (5, 3) {
                let behind = start.cast.iter().filter(|s| s.slot > 0).count();
                assert_eq!(behind, 15);
            }
            // The row's beats: he kneels from 0.1 to 1.1, the others turn at 0.5, the
            // fixture opens at 0.6, the gift is given at 1.0.
            let stance = |run: &Run, id: EntityId| run.zone.player(id).unwrap().staged;
            steps(&mut run, 0.15);
            assert_eq!(stance(&run, humans[0]), Some(anim::KNEEL));
            assert!(
                all[1..]
                    .iter()
                    .all(|id| stance(&run, *id) == Some(anim::IDLE))
            );
            assert!(run.scenes.states.is_empty() && given.load(Ordering::SeqCst) == 0);
            steps(&mut run, 0.5);
            for mate in &humans[1..] {
                assert!((run.zone.player(*mate).unwrap().mover.yaw - YAW).abs() < 0.01);
            }
            let moved = (3, "open".to_string(), ticks(0.4, run.rate), Ease::Back);
            assert_eq!(run.scenes.states.as_slice(), std::slice::from_ref(&moved));
            assert_eq!(given.load(Ordering::SeqCst), 0);
            steps(&mut run, 0.4);
            assert_eq!(given.load(Ordering::SeqCst), 1);
            steps(&mut run, 0.2);
            assert_eq!(stance(&run, humans[0]), Some(anim::IDLE), "he is up again");
            assert!(ended(&run).is_empty());
            // Its time is up: everybody is free where the scene left him; the players
            // are told; nothing fired twice.
            steps(&mut run, 0.8);
            assert!(all.iter().all(|id| !held(&run, *id)));
            assert_eq!(
                ended(&run),
                humans
                    .iter()
                    .map(|h| (*h, Ending::Done))
                    .collect::<Vec<_>>()
            );
            for seat in &start.cast {
                assert_eq!(at(&run, seat.id), Vec3::from(seat.at));
            }
            assert_eq!(run.scenes.states, [moved]);
            assert_eq!(given.load(Ordering::SeqCst), 1);
            assert!(run.scenes.playing.is_empty());
        }
    }

    /// Every refusal has its sentence, and has done nothing: nobody is held, nobody is
    /// told, nothing is given.
    #[tokio::test]
    async fn a_scene_that_is_refused_has_done_nothing() {
        let (mut run, humans, minds) = party(TickRate::COMBAT, 2, 1);
        let given = Shared::new(AtomicUsize::new(0));
        let (me, mate) = (humans[0], humans[1]);
        let refused = |run: &mut Run, why: W| {
            assert_eq!(run.scene_begin(ask(me, &given)).err(), Some(w(why)));
            let all = humans.iter().chain(&minds);
            assert!(all.clone().all(|id| !held(run, *id)));
            assert!(run.scenes.said.is_empty() && run.scenes.playing.is_empty());
            assert_eq!(given.load(Ordering::SeqCst), 0);
        };
        run.zone.tick = 10_000;
        // The trigger is down, or on his way to another zone.
        run.zone.player_mut(me).unwrap().alive = false;
        refused(&mut run, W::SaidNotNowText);
        run.zone.player_mut(me).unwrap().alive = true;
        run.zone.set_ghost(me, true);
        refused(&mut run, W::SaidNotNowText);
        run.zone.set_ghost(me, false);
        // No such row.
        let mut no_row = ask(me, &given);
        no_row.scene = "nothing".into();
        assert_eq!(run.scene_begin(no_row).err(), Some(w(W::SaidNotNowText)));
        // Somebody of the cast dealt or took a blow within the row's calm: a companion's
        // counts as his commander's own.
        let calm = ticks(2.0, run.rate);
        for body in [me, mate, minds[1]] {
            run.zone.player_mut(body).unwrap().struck_at = Some(10_000 - calm + 1);
            refused(&mut run, W::SaidNotInFightText);
            run.zone.player_mut(body).unwrap().struck_at = Some(10_000 - calm);
        }
        // A bane that ticks on one of them is a fight for the gear's lock and none here.
        run.zone.player_mut(mate).unwrap().fought_at = Some(10_000);
        // Somebody who is not of the cast fights in the room.
        let (master, _) = run.director.creatures_of(&run.zone, "yard#2")[0];
        run.zone.player_mut(master).unwrap().struck_at = Some(10_000);
        refused(&mut run, W::SaidSceneFightNearText);
        run.zone.player_mut(master).unwrap().struck_at = None;
        // Now it begins; and a second ask at the same anchor is told to wait.
        let first = run.scene_begin(ask(me, &given));
        assert!(first.is_ok(), "{first:?}");
        let stranger = run.zone.add_player_at(
            run.zone.player(me).unwrap().sheet.build.clone(),
            1,
            Vec3::new(-220.0, 150.0, REST),
            0.0,
        );
        assert_eq!(
            run.scene_begin(ask(stranger, &given)).err(),
            Some(w(W::SaidSceneBusyText))
        );
        assert!(!held(&run, stranger));
        // Whom a scene holds can begin none.
        assert_eq!(
            run.scene_begin(ask(mate, &given)).err(),
            Some(w(W::SaidNotNowText))
        );
        assert_eq!(run.scenes.playing.len(), 1);
    }

    /// Every way a scene ends: the fixture is moved and the gift given exactly once,
    /// everybody is free, and the players are told why.
    #[tokio::test]
    async fn however_a_scene_ends_what_it_gives_is_given_once() {
        type Way = (&'static str, Ending, fn(&mut Run, &[EntityId], u16));
        let ways: [Way; 9] = [
            (
                "one leaves, the other watches on",
                Ending::Done,
                |run, h, id| {
                    run.scene_leave(h[0], id);
                    steps(run, 1.0);
                    assert!(held(run, h[0]), "his body keeps its mark");
                },
            ),
            (
                "both leave at once, in the lead",
                Ending::AllLeft,
                |run, h, id| {
                    run.scene_leave(h[0], id);
                    run.scene_leave(h[1], id);
                },
            ),
            ("both leave in the middle", Ending::AllLeft, |run, h, id| {
                steps(run, 0.8);
                run.scene_leave(h[0], id);
                run.scene_leave(h[1], id);
            }),
            (
                "a blow would have landed on one of them",
                Ending::Danger,
                |run, h, _| {
                    steps(run, 0.5);
                    run.zone.step(run.world.collision());
                    run.zone.events.clear();
                    run.scenes_step(&[ZoneEvent::Spared {
                        target: h[1],
                        attacker: 9999,
                    }]);
                },
            ),
            (
                "somebody else fights in the room",
                Ending::Danger,
                |run, _, _| {
                    steps(run, 0.5);
                    let (master, _) = run.director.creatures_of(&run.zone, "yard#2")[0];
                    let next = run.zone.tick + 1;
                    run.zone.player_mut(master).unwrap().struck_at = Some(next);
                },
            ),
            ("the zone ends every scene", Ending::Cut, |run, _, _| {
                steps(run, 0.4);
                run.scenes_end_all();
            }),
            (
                "the trigger's body is gone at the first beat; his mate watches on",
                Ending::Done,
                |run, h, _| {
                    step(run);
                    run.zone.remove_player(h[0]);
                },
            ),
            ("both bodies are gone", Ending::Empty, |run, h, _| {
                steps(run, 0.3);
                run.zone.remove_player(h[0]);
                run.zone.remove_player(h[1]);
            }),
            (
                "one travels: he is out at the ticket, the other watches on",
                Ending::Done,
                |run, h, _| {
                    steps(run, 0.3);
                    run.zone.set_ghost(h[1], true);
                    step(run);
                    assert!(!held(run, h[1]) && held(run, h[0]));
                },
            ),
        ];
        for (what, why, way) in ways {
            let (mut run, humans, _) = party(TickRate::COMBAT, 2, 0);
            let before = at(&run, humans[1]);
            let given = Shared::new(AtomicUsize::new(0));
            let id = run.scene_begin(ask(humans[0], &given)).unwrap();
            way(&mut run, &humans, id);
            steps(&mut run, 2.5);
            assert!(run.scenes.playing.is_empty(), "{what}");
            assert_eq!(given.load(Ordering::SeqCst), 1, "{what}: the gift");
            assert_eq!(run.scenes.states.len(), 1, "{what}: the fixture");
            let here = |id: &&EntityId| run.zone.player(**id).is_some();
            assert!(
                humans.iter().filter(here).all(|id| !held(&run, *id)),
                "{what}"
            );
            let whys: Vec<Ending> = ended(&run).into_iter().map(|e| e.1).collect();
            assert_eq!(whys, [why, why], "{what}");
            // A scene that ends in its lead has moved nobody.
            if what.contains("in the lead") {
                assert_eq!(at(&run, humans[1]), before, "{what}");
                assert!(!run.zone.player(humans[1]).unwrap().placed);
            }
        }
    }

    /// Who is not in the cast is not moved, held or told: a mate who is down, one outside
    /// the room, one further off than the row's `within`, a stranger, one who walks in
    /// while it plays. And a place a stranger stands on is passed over.
    #[tokio::test]
    async fn who_is_not_in_the_cast_is_left_alone() {
        let (mut run, humans, _) = party(TickRate::COMBAT, 4, 0);
        let (me, down, far, out) = (humans[0], humans[1], humans[2], humans[3]);
        run.zone.player_mut(down).unwrap().alive = false;
        run.zone.set_hold(down, true);
        // The room is the yard's area: one of them stands outside it.
        Arc::get_mut(&mut run.world).unwrap().areas[0].min.y = -100.0;
        run.zone.player_mut(out).unwrap().mover.mv.origin = Vec3::new(-220.0, -150.0, REST);
        let stranger = run.zone.add_player_at(
            run.zone.player(me).unwrap().sheet.build.clone(),
            1,
            Vec3::new(-16.0, 56.0, REST),
            0.0,
        );
        let before: Vec<Vec3> = [down, out, stranger]
            .iter()
            .map(|id| at(&run, *id))
            .collect();
        let given = Shared::new(AtomicUsize::new(0));
        run.scene_begin(ask(me, &given)).unwrap();
        let FromZone::Scene(start) = run.scenes.said[0].1.clone() else {
            panic!();
        };
        let cast: Vec<EntityId> = start.cast.iter().map(|s| s.id).collect();
        assert_eq!(cast, [me, far], "the two who are alive and in the room");
        // The stranger stands on the opener's mark: the opener takes the next.
        assert_eq!(start.cast[0].mark, 1);
        // One walks in while it plays.
        let late = run.zone.add_player_at(
            run.zone.player(me).unwrap().sheet.build.clone(),
            1,
            Vec3::new(-220.0, 60.0, REST),
            0.0,
        );
        run.zone.set_party(late, run.zone.player(me).unwrap().party);
        steps(&mut run, 1.0);
        for (id, was) in [down, out, stranger].iter().zip(before) {
            assert!(!held(&run, *id) && at(&run, *id) == was);
        }
        assert!(!held(&run, late));
        let told: Vec<EntityId> = run.scenes.said.iter().map(|s| s.0).collect();
        assert_eq!(told, [me, far]);
        // `within`: a row that casts only who stands near its anchor.
        steps(&mut run, 2.0);
        Arc::make_mut(&mut run.pack)
            .scenes
            .iter_mut()
            .for_each(|s| s.within = 150.0);
        run.scenes.said.clear();
        run.zone.player_mut(far).unwrap().mover.mv.origin = Vec3::new(-220.0, 150.0, REST);
        run.scene_begin(ask(me, &given)).unwrap();
        let told: Vec<EntityId> = run.scenes.said.iter().map(|s| s.0).collect();
        assert_eq!(told, [me], "his mate is 200 units off");
        assert!(!held(&run, far));
    }

    /// A room with no place left: a member the marks cannot seat keeps his own place, is
    /// held as the cast is, and is not moved.
    #[tokio::test]
    async fn a_member_no_place_is_left_for_keeps_his_own() {
        let (mut run, humans, minds) = party(TickRate::COMBAT, 1, 3);
        // A row of one mark and one place behind it.
        for row in &mut Arc::make_mut(&mut run.pack).scenes {
            row.sets[0].marks.truncate(1);
            row.sets[0].squad.truncate(1);
            row.cast = CastRule::Alone;
        }
        let given = Shared::new(AtomicUsize::new(0));
        let before = at(&run, minds[2]);
        run.scene_begin(ask(humans[0], &given)).unwrap();
        let FromZone::Scene(start) = run.scenes.said[0].1.clone() else {
            panic!();
        };
        let seats: Vec<(u8, u8)> = start.cast.iter().map(|s| (s.mark, s.slot)).collect();
        assert_eq!(seats, [(0, 0), (0, 1), (NO_MARK, 0), (NO_MARK, 0)]);
        steps(&mut run, 0.5);
        assert!(held(&run, minds[2]) && at(&run, minds[2]) == before);
        assert!(!run.zone.player(minds[2]).unwrap().placed);
    }

    /// An anchor that names no set gets the row's own where a party can stand on it, and
    /// else the named set with the most marks to stand on; a set it names is taken as it is.
    #[tokio::test]
    async fn an_anchor_that_names_no_set_gets_the_one_that_seats_a_party() {
        let (mut run, humans, _) = party(TickRate::COMBAT, 1, 0);
        // The row's own marks lie beyond the room's wall, but for the opener's; `few`
        // seats three; `rank` and `ranks` seat five, and `ranks` has the more to stand on.
        for row in &mut Arc::make_mut(&mut run.pack).scenes {
            let rank = row.sets[0].clone();
            let beyond = |set: &MarkSet, name: &str, from: usize| {
                let mut set = set.clone();
                set.name = name.into();
                set.marks
                    .iter_mut()
                    .skip(from)
                    .for_each(|m| m.at[0] = -400.0);
                set
            };
            let mut ranks = beyond(&rank, "ranks", 5);
            ranks.marks.push(Mark {
                at: [86.0, 0.0],
                face: Face::Degrees(180.0),
            });
            let rank = beyond(&rank, "rank", 5);
            row.sets = vec![beyond(&rank, "", 1), beyond(&rank, "few", 3), rank, ranks];
        }
        let given = Shared::new(AtomicUsize::new(0));
        let set = |run: &mut Run, name: Option<&str>| {
            run.scenes.said.clear();
            let mut ask = ask(humans[0], &given);
            ask.set = name.map(str::to_string);
            run.scene_begin(ask).unwrap();
            let FromZone::Scene(start) = run.scenes.said[0].1.clone() else {
                panic!();
            };
            run.scenes_end_all();
            start.set
        };
        assert_eq!(
            set(&mut run, None),
            3,
            "the named set with the most marks to stand on"
        );
        assert_eq!(
            set(&mut run, Some("few")),
            1,
            "the one the anchor names, as it is"
        );
        assert_eq!(set(&mut run, Some("no such set")), 0);
        // Where the row's own seats a party it is the row's own.
        for row in &mut Arc::make_mut(&mut run.pack).scenes {
            row.sets[0] = row.sets[2].clone();
            row.sets[0].name = String::new();
        }
        assert_eq!(set(&mut run, None), 0);
    }

    /// The first time a player meets a row at an anchor it is played whole; when every
    /// player of the cast has had it there, its short row is played; with a newcomer
    /// among them, or at another anchor, the whole one again.
    #[tokio::test]
    async fn the_short_row_is_for_a_cast_that_has_all_seen_the_whole_one_here() {
        let (mut run, humans, _) = party(TickRate::COMBAT, 2, 0);
        let (me, mate) = (humans[0], humans[1]);
        run.zone.player_mut(mate).unwrap().mover.mv.origin = Vec3::new(-220.0, -150.0, REST);
        Arc::get_mut(&mut run.world).unwrap().areas[0].min.y = -100.0;
        let given = Shared::new(AtomicUsize::new(0));
        let row = |run: &mut Run, ask: SceneAsk| {
            run.scenes.said.clear();
            run.scene_begin(ask).unwrap();
            let FromZone::Scene(start) = run.scenes.said[0].1.clone() else {
                panic!();
            };
            steps(run, 2.5);
            run.pack.scenes[start.row as usize].key.clone()
        };
        assert_eq!(row(&mut run, ask(me, &given)), "bow");
        assert_eq!(row(&mut run, ask(me, &given)), "bow_again");
        // His mate comes into the room: he has not seen it here.
        run.zone.player_mut(mate).unwrap().mover.mv.origin = Vec3::new(-220.0, 150.0, REST);
        assert_eq!(row(&mut run, ask(me, &given)), "bow");
        assert_eq!(row(&mut run, ask(mate, &given)), "bow_again");
        // Another fixture: whole again.
        let mut other = ask(me, &given);
        other.anchor = Anchor::Fixture {
            index: 4,
            frame: frame(),
            room: String::new(),
            points: Vec::new(),
        };
        assert_eq!(row(&mut run, other), "bow");
        assert_eq!(given.load(Ordering::SeqCst), 5);
    }

    /// A row that stages nobody: nobody is held or moved, its anchor is not busy (two
    /// may listen at once), its pictures go to the players its rule names with an empty
    /// cast, and its gift is given at its beat.
    #[tokio::test]
    async fn a_scene_that_stages_nobody_holds_nobody() {
        let (mut run, humans, _) = party(TickRate::COMBAT, 2, 0);
        let (master, _) = run.director.creatures_of(&run.zone, "yard#2")[0];
        Arc::make_mut(&mut run.pack).scenes.push(SceneDef {
            key: "speaks".into(),
            about: About::Body,
            stage: Stage::None,
            squads: Squads::Stay,
            cast: CastRule::Alone,
            others: Others::Shown,
            lasts: 1.5,
            sets: vec![MarkSet::default()],
            beats: vec![beat(0.5, BeatKind::Gift)],
            ..SceneDef::default()
        });
        let given = Shared::new(AtomicUsize::new(0));
        let speaks = |trigger: EntityId| SceneAsk {
            scene: "speaks".into(),
            anchor: Anchor::Body(master),
            ..ask(trigger, &given)
        };
        let before = at(&run, humans[0]);
        run.scene_begin(speaks(humans[0])).unwrap();
        run.scene_begin(speaks(humans[1])).unwrap();
        assert!(!held(&run, humans[0]) && !held(&run, humans[1]) && !held(&run, master));
        let told: Vec<(EntityId, usize)> = run
            .scenes
            .said
            .iter()
            .filter_map(|(to, msg)| match msg {
                FromZone::Scene(start) => Some((*to, start.cast.len())),
                _ => None,
            })
            .collect();
        assert_eq!(told, [(humans[0], 0), (humans[1], 0)]);
        steps(&mut run, 0.8);
        assert_eq!(given.load(Ordering::SeqCst), 2);
        assert_eq!(at(&run, humans[0]), before);
        steps(&mut run, 1.0);
        assert_eq!(ended(&run).len(), 2);
        assert!(run.scenes.states.is_empty());
    }

    /// A scene about a body: he is held and posed as the cast is, the marks are in his
    /// frame, and he is let go a moment after the cast.
    #[tokio::test]
    async fn the_body_a_scene_is_about_is_held_a_moment_longer() {
        let (mut run, humans, _) = party(TickRate::COMBAT, 1, 0);
        let (master, _) = run.director.creatures_of(&run.zone, "yard#2")[0];
        let boss = run.zone.player_mut(master).unwrap();
        boss.mover.mv.origin = AT + Vec3::Z * REST;
        boss.mover.yaw = YAW;
        Arc::make_mut(&mut run.pack).scenes.push(SceneDef {
            key: "boss".into(),
            about: About::Body,
            lasts: 1.0,
            anchor_after: 0.5,
            beats: vec![beat(
                0.2,
                BeatKind::Pose {
                    who: Role::Anchor,
                    stance: anim::CAST,
                    clip: String::new(),
                    secs: 0.0,
                },
            )],
            ..bow()
        });
        let given = Shared::new(AtomicUsize::new(0));
        let about = SceneAsk {
            scene: "boss".into(),
            anchor: Anchor::Body(master),
            ..ask(humans[0], &given)
        };
        run.scene_begin(about).unwrap();
        assert!(held(&run, master) && held(&run, humans[0]));
        steps(&mut run, 0.6);
        assert_eq!(run.zone.player(master).unwrap().staged, Some(anim::CAST));
        assert!((at(&run, humans[0]) - Vec3::new(-16.0, 56.0, REST)).length() < 0.6);
        steps(&mut run, 0.8);
        assert!(!held(&run, humans[0]), "the cast is free");
        assert_eq!(run.zone.player(master).unwrap().staged, Some(anim::IDLE));
        steps(&mut run, 0.6);
        assert!(!held(&run, master));
    }

    /// At a town's twenty ticks a second and a fight's sixty-four the same things happen
    /// in the same order, each within a tick of its time.
    #[tokio::test]
    async fn a_scene_is_the_same_at_twenty_and_at_sixty_four_ticks_a_second() {
        let play = |rate: TickRate| {
            let (mut run, humans, _) = party(rate, 2, 0);
            let given = Shared::new(AtomicUsize::new(0));
            run.scene_begin(ask(humans[0], &given)).unwrap();
            let mut log: Vec<(&'static str, f32)> = Vec::new();
            let mut was = (false, None, 0.0f32, 0usize, 0usize, true);
            for tick in 0..ticks(3.0, rate) {
                step(&mut run);
                let t = (tick + 1) as f32 * rate.dt() - 0.25;
                let (me, mate) = (
                    run.zone.player(humans[0]).unwrap(),
                    run.zone.player(humans[1]).unwrap(),
                );
                let now = (
                    me.placed,
                    me.staged,
                    mate.mover.yaw,
                    run.scenes.states.len(),
                    given.load(Ordering::SeqCst),
                    mate.staged.is_some(),
                );
                let mut note = |what: &'static str, changed: bool| {
                    if changed {
                        log.push((what, t));
                    }
                };
                note("put", now.0 != was.0);
                note(
                    "kneels",
                    now.1 == Some(anim::KNEEL) && was.1 != Some(anim::KNEEL),
                );
                note(
                    "rises",
                    was.1 == Some(anim::KNEEL) && now.1 == Some(anim::IDLE),
                );
                note("turns", tick > ticks(0.3, rate) && now.2 != was.2);
                note("opens", now.3 != was.3);
                note("gives", now.4 != was.4);
                note("free", was.5 && !now.5);
                was = now;
            }
            log
        };
        let (slow, fast) = (play(TickRate::TOWN), play(TickRate::COMBAT));
        let names = |log: &[(&'static str, f32)]| log.iter().map(|l| l.0).collect::<Vec<_>>();
        assert_eq!(
            names(&slow),
            ["put", "kneels", "turns", "opens", "gives", "rises", "free"]
        );
        assert_eq!(names(&slow), names(&fast));
        for (log, tick) in [(&slow, 0.05), (&fast, 1.0 / 64.0)] {
            for ((what, t), due) in log.iter().zip([0.0, 0.1, 0.5, 0.6, 1.0, 1.1, 2.0]) {
                assert!(
                    (t - due).abs() <= tick * 1.01,
                    "{what} at {t}, due at {due}"
                );
            }
        }
    }

    /// A game master's word plays a row before his own body; a row nobody has is said so.
    #[tokio::test]
    async fn a_game_master_plays_a_row_before_his_own_body() {
        let (mut run, id) = a_yard(true, "soldier", Mode::Action, "sword");
        assert_eq!(
            run.gm_scene(id, "bow").err(),
            Some("no scene bow".to_string())
        );
        Arc::make_mut(&mut run.pack).scenes.push(bow());
        // He stands in the room's north-west and looks east: the row's marks are before
        // the point 64 ahead of him, which looks back at him.
        run.zone.player_mut(id).unwrap().mover.mv.origin = Vec3::new(-200.0, 140.0, REST);
        assert_eq!(run.gm_scene(id, "bow"), Ok(()));
        assert!(held(&run, id));
        steps(&mut run, 0.4);
        let p = run.zone.player(id).unwrap();
        assert!(
            (p.mover.mv.origin - Vec3::new(-182.0, 140.0, REST)).length() < 0.6,
            "{:?}",
            p.mover.mv.origin
        );
        assert!((p.mover.yaw - 0.0).abs() < 0.01 || (p.mover.yaw - 360.0).abs() < 0.01);
    }
}
