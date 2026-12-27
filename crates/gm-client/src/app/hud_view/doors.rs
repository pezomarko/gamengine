use super::*;
use gm_core::fixture::{FixtureIs, Fixtures, chest, door};
use gm_words::order::Gone;
use gm_words::{W, fixture as said, num, say};
use std::time::Duration;

/// What stands between the own body and its stage, or its way on (START.md 5, "Doors"): the
/// first shut door of the rooms before that stage, and how far its opening is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Step {
    /// The room is won: its chest holds the key.
    Chest(usize),
    /// The raid holds the key.
    Door(usize),
    /// The door is shut and the chest with its key is guarded.
    Locked(usize, usize),
}

impl Step {
    /// `own`: the own stage's place on the journey; `None` for one who has walked it, who is
    /// shown what can be done and sent to no fight. `stage_of`: the stage fought in a room.
    pub(super) fn of(
        all: &Fixtures,
        tick: u32,
        own: Option<usize>,
        stage_of: impl Fn(&str) -> Option<usize>,
    ) -> Option<Step> {
        let shut =
            |i: usize| all.is(i) == Some(FixtureIs::Door) && all.state(i) == Some(door::SHUT);
        let after = |i: usize| Some((stage_of(&all.placed()[i].room)?, i));
        let (_, door) = (0..all.len())
            .filter(|&i| shut(i))
            .filter_map(after)
            .filter(|(room, _)| own.is_none_or(|own| *room < own))
            .min()?;
        let Some(chest) = all.opened_by(door) else {
            return Some(Step::Door(door));
        };
        match all.state(chest)? {
            chest::GUARDED => own.map(|_| Step::Locked(door, chest)),
            _ if all.key_held(door, tick) => Some(Step::Door(door)),
            _ => Some(Step::Chest(chest)),
        }
    }

    /// The one the mark of the way stands on.
    fn at(self) -> usize {
        match self {
            Step::Chest(i) | Step::Door(i) | Step::Locked(i, _) => i,
        }
    }

    pub(super) fn goal(self, all: &Fixtures, me: Vec3) -> GoalFacts {
        let p = &all.placed()[self.at()];
        // (On a door the mark stands over the lock, whose light it would hide.)
        let over = match all.is(self.at()) {
            Some(FixtureIs::Door) => Vec3::Z * 44.0,
            _ => Vec3::ZERO,
        };
        GoalFacts {
            at: p.origin + over,
            name: gm_words::capital(said::the(&p.key)),
            dist: (p.origin - me).length(),
            here: all.in_reach(self.at(), facts::feet_of(me)),
        }
    }

    pub(super) fn task(self, all: &Fixtures) -> String {
        let key = |i: usize| all.placed()[i].key.as_str();
        match self {
            Step::Chest(i) | Step::Door(i) => said::task(key(i)),
            Step::Locked(door, chest) => said::way_locked(key(door), key(chest)),
        }
    }
}

/// Whether this raid can still give the fight of `encounter`, read from the chest its
/// creatures guard: it is won in this raid, so who still has it before him waits for a
/// dungeon made new. Won before he came (`came`: the zone's tick this client first knew),
/// or five seconds ago and more: the pass of one who took part is written by then.
pub(super) fn gone(
    all: &Fixtures,
    tick: u32,
    encounter: &str,
    second: u32,
    came: Option<u32>,
    won: &Won,
) -> Option<Gone> {
    let its =
        |i: &usize| all.is(*i) == Some(FixtureIs::Chest) && all.placed()[*i].encounter == encounter;
    let chest = (0..all.len()).find(its)?;
    let now = all.now()[chest];
    if now.state == chest::GUARDED {
        return None;
    }
    let fell = won.at(chest).unwrap_or(now.since);
    let since = |tick: u32| gm_core::sim::tick_delta(tick, fell);
    if came.is_some_and(|came| since(came) >= 0) {
        return Some(Gone::BeforeHeCame);
    }
    (since(tick) > 5 * second as i32).then_some(Gone::WithoutHim)
}

#[derive(Default)]
pub(crate) struct Won(Vec<(usize, u32)>);

impl Won {
    fn step(&mut self, all: &Fixtures) {
        let down =
            |i: usize| all.is(i) == Some(FixtureIs::Chest) && all.state(i) != Some(chest::GUARDED);
        self.0.retain(|(i, _)| down(*i));
        for i in (0..all.len()).filter(|i| down(*i)) {
            if self.at(i).is_none() {
                self.0.push((i, all.now()[i].since));
            }
        }
    }

    fn at(&self, chest: usize) -> Option<u32> {
        let (_, at) = self.0.iter().find(|(i, _)| *i == chest)?;
        Some(*at)
    }
}

pub(crate) fn out_of_here(marks: &HudMarks) -> Option<(&gm_bsp::Goal, &str)> {
    let mut goals = marks.goals.iter();
    goals.find_map(|g| Some((g, g.key.strip_prefix("to:")?)))
}

/// Where the tracker sends one whose stage this raid cannot give: the way out of the place
/// (the map's first goal to another zone), by that zone's name.
pub(super) fn way_out(marks: &HudMarks, me: Vec3) -> Option<GoalFacts> {
    let (goal, zone) = out_of_here(marks)?;
    Some(GoalFacts {
        at: goal.origin,
        name: gm_words::find("place", zone, "name")
            .unwrap_or(zone)
            .to_string(),
        dist: (goal.origin - me).length(),
        here: marks.is_here(&goal.key, goal.origin, me),
    })
}

/// How long the chip of a key is lit as it lands, and how long it takes to go.
const LANDS: Duration = Duration::from_millis(500);
const GOES: Duration = Duration::from_millis(300);

/// The raid's keys as the HUD has shown them: which door each is for, since when, and since
/// when it is used.
#[derive(Default)]
pub(crate) struct Keys(Vec<(usize, Instant, Option<Instant>)>);

impl Keys {
    /// This frame of the HUD's: `held` are the doors whose key the raid holds. (While a
    /// scene has the frame the HUD is not drawn, and a key lands after it.)
    fn step(&mut self, held: &[usize], now: Instant) {
        for (door, _, gone) in &mut self.0 {
            if !held.contains(door) {
                gone.get_or_insert(now);
            }
        }
        self.0
            .retain(|(_, _, gone)| gone.is_none_or(|at| now.duration_since(at) < GOES));
        for door in held {
            let is = |k: &(usize, Instant, Option<Instant>)| k.0 == *door && k.2.is_none();
            if !self.0.iter().any(is) {
                self.0.push((*door, now, None));
            }
        }
    }

    pub(super) fn facts(&self, all: &Fixtures, pack: &ContentPack) -> Vec<KeyFacts> {
        let left = |since: &Instant, of: Duration| {
            1.0 - (since.elapsed().as_secs_f32() / of.as_secs_f32()).min(1.0)
        };
        let chip = |(door, since, gone): &(usize, Instant, Option<Instant>)| {
            let p = all.placed().get(*door)?;
            let model = &pack.fixtures.get(p.kind)?.key_model;
            Some(KeyFacts {
                icon: format!("fixture/{model}"),
                name: said::key(&p.key).to_string(),
                fresh: left(since, LANDS),
                there: gone.as_ref().map_or(1.0, |gone| left(gone, GOES)),
            })
        };
        self.0.iter().filter_map(chip).collect()
    }
}

/// The tracker's line of the clock that runs when the raid's last fight is won.
pub(super) fn closes_in(at: Instant) -> String {
    let left = at.saturating_duration_since(Instant::now()).as_millis();
    let time = num::clock(left.min(u128::from(u32::MAX)) as u32);
    say(W::UiHudClosesIn, &[("time", time.as_str().into())])
}

impl Online {
    /// Why this raid can no longer give a stage of the journey (START.md 5, "Doors"), if
    /// it cannot: the stage is fought on this map, its room is down, and no part of that
    /// fight is this body's (the zone tells one while the fight is on, and while its wash
    /// is owed: the Antechamber's is still to be had at the shrine).
    pub(crate) fn stage_gone(
        &self,
        pack: &ContentPack,
        stage: &gm_core::build::StageDef,
    ) -> Option<Gone> {
        let c = self.client.as_ref()?;
        let passed = |j: &gm_net::control::Journey| j.has(&stage.trial);
        if self.hud.journey.as_ref().is_some_and(passed) {
            return None;
        }
        let fight = pack.trials.iter().find(|t| t.key == stage.trial)?;
        if fight.map != self.zone_name || self.hud.part_of(&fight.key).is_some() {
            return None;
        }
        let (all, tick) = (c.fixtures(), c.zone_tick());
        let hud = &self.hud;
        gone(all, tick, &fight.encounter, c.rate.hz(), hud.came, &hud.won)
    }

    /// Before the HUD's facts are read: which keys the raid holds, and since which of the
    /// zone's ticks this client knows the place.
    pub(in crate::app) fn hud_keys(&mut self) {
        let o = self;
        let Some(c) = &o.client else { return };
        if c.synced() {
            o.hud.came.get_or_insert(c.zone_tick());
        }
        let (all, tick) = (c.fixtures(), c.zone_tick());
        let held = (0..all.len()).filter(|&i| crate::fixtures::to_unlock(all, i, tick));
        let held: Vec<usize> = held.collect();
        o.hud.keys.step(&held, Instant::now());
        o.hud.won.step(all);
    }
}

impl App {
    /// `FromZone::Closing`: the place closes in so many milliseconds, or no clock runs.
    pub(in crate::app) fn on_closing(&mut self, ms: Option<u32>) {
        if let Some(o) = self.online.as_mut() {
            o.hud.closes = ms.map(|ms| Instant::now() + Duration::from_millis(u64::from(ms)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gm_core::fixture::{FixtureKind, Motion, Placed};

    /// The Gate's door and chest and the Hall's, in the order a map might have them.
    fn two_rooms() -> Fixtures {
        let kind = |is| FixtureKind {
            is,
            ..Default::default()
        };
        let at = |key: &str, kind, room: &str, opens| Placed {
            key: key.into(),
            kind,
            room: room.into(),
            opens,
            ..Default::default()
        };
        let placed = vec![
            at("chest_hall", 1, "hall", Some(1)),
            at("door_antechamber", 0, "hall", None),
            at("door_hall", 0, "gate", None),
            at("chest_gate", 1, "gate", Some(2)),
        ];
        Fixtures::new(placed, &[kind(FixtureIs::Door), kind(FixtureIs::Chest)])
    }

    #[test]
    fn the_way_is_the_first_shut_door_before_one_s_stage() {
        let mut all = two_rooms();
        let stage_of = |room: &str| {
            ["gate", "hall", "antechamber"]
                .iter()
                .position(|r| *r == room)
        };
        let step = |all: &Fixtures, own| Step::of(all, 100, own, stage_of);
        // His own room is before him: no door is in his way.
        assert_eq!(step(&all, Some(0)), None);
        // A second raid: the Hall is his, and the Gate's guards stand again.
        assert_eq!(step(&all, Some(1)), Some(Step::Locked(2, 3)));
        assert_eq!(step(&all, Some(2)), Some(Step::Locked(2, 3)));
        assert_eq!(step(&all, None), None, "nobody is sent to a fight");
        let locked = step(&all, Some(1)).unwrap();
        assert_eq!(
            locked.task(&all),
            "The door to the Hall is locked. Its key lies in the Gate's chest."
        );
        all.set(3, chest::READY, Motion::NONE, 10);
        for own in [Some(1), None] {
            assert_eq!(step(&all, own), Some(Step::Chest(3)));
        }
        assert_eq!(Step::Chest(3).task(&all), "Open the chest.");
        all.set(3, chest::OPEN, Motion::NONE, 20);
        assert_eq!(step(&all, Some(1)), Some(Step::Door(2)));
        assert_eq!(Step::Door(2).task(&all), "Open the door to the Hall.");
        assert_eq!(
            Step::Door(2).goal(&all, Vec3::ZERO).name,
            "The door to the Hall"
        );
        all.set(2, door::OPEN, Motion::NONE, 30);
        assert_eq!(step(&all, Some(1)), None);
        assert_eq!(step(&all, Some(2)), Some(Step::Locked(1, 0)));
    }

    fn built(map: &str) -> Bsp {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/maps/built");
        Bsp::load(std::path::Path::new(&format!("{dir}/{map}.bsp"))).expect("the map is built")
    }

    fn round(at: Vec3) -> impl Iterator<Item = Vec3> {
        let step = |i: i32| (i as f32 * 0.196_35).sin_cos();
        (0..32).flat_map(move |i| {
            let (y, x) = step(i);
            (0..60).map(move |far| at + Vec3::new(x, y, 0.0) * (far * 4) as f32)
        })
    }

    #[test]
    fn a_door_is_here_where_e_opens_it() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
        let pack = gm_content::load_dir(std::path::Path::new(dir), crate::describe::RATE);
        let pack = pack.expect("the content");
        let placed = gm_bsp::fixtures::placed(&built("dungeon").fixtures(), &pack.fixtures);
        let all = Fixtures::new(placed, &pack.fixtures);
        assert_eq!(all.len(), 8);
        let up = Vec3::Z * -Hull::Player.mins().z;
        for i in 0..all.len() {
            let p = &all.placed()[i];
            let step = match all.is(i) {
                Some(FixtureIs::Door) => Step::Door(i),
                _ => Step::Chest(i),
            };
            let (mut near, mut waits) = (0, 0);
            for feet in round(p.origin) {
                let goal = step.goal(&all, feet + up);
                let opens = crate::app::doors::at_hand(&all, feet) == Some(i);
                assert_eq!(goal.here, opens, "{} from {}", p.key, feet - p.origin);
                assert_eq!(goal.far().is_none(), opens, "{}", p.key);
                near += opens as u32;
                waits += (!opens && goal.dist <= facts::HERE_UNITS) as u32;
            }
            assert!(near > 0 && waits > 0, "{}: {near} {waits}", p.key);
        }
    }

    #[test]
    fn what_e_is_pressed_at_is_here_where_e_answers() {
        let up = Vec3::Z * -Hull::Player.mins().z;
        for (map, keys) in [
            ("town", &["rite", "to:dungeon", "to:arena"][..]),
            ("dungeon", &["rite", "shrine", "to:town"]),
        ] {
            let bsp = built(map);
            let marks = HudMarks::of(&bsp);
            for key in keys {
                let goal = marks.goals.iter().find(|g| g.key == *key).expect(key);
                let answers = |feet: Vec3| match key.strip_prefix("to:") {
                    Some(zone) => bsp.door_at(feet).is_some_and(|door| door.to == zone),
                    None => {
                        let class = if *key == "rite" {
                            "gm_altar"
                        } else {
                            "gm_shrine"
                        };
                        let by = |p: Vec3| gm_net::control::stall_in_reach(p.into(), feet.into());
                        bsp.points(class).into_iter().any(by)
                    }
                };
                let floor = goal.origin - up;
                assert!(marks.is_here(key, goal.origin, goal.origin), "{map} {key}");
                for feet in round(floor) {
                    let here = marks.is_here(key, goal.origin, feet + up);
                    assert_eq!(here, answers(feet), "{map} {key} from {}", feet - floor);
                }
            }
        }
        let marks = HudMarks::default();
        let at = |x: f32| marks.is_here("gate", Vec3::ZERO, Vec3::X * x);
        assert!(at(96.0) && !at(97.0), "a place is here within three metres");
    }

    #[test]
    fn a_room_won_is_told_to_who_has_it_before_him_still() {
        let mut all = two_rooms();
        // (He came at the zone's tick 500.)
        let mut seen = Won::default();
        let mut won = |all: &Fixtures, tick| {
            seen.step(all);
            gone(all, tick, "", 64, Some(500), &seen)
        };
        assert_eq!(won(&all, 1000), None);
        all.set(0, chest::READY, Motion::NONE, 1000);
        assert_eq!(won(&all, 1100), None, "the pass is on its way");
        assert_eq!(won(&all, 1400), Some(Gone::WithoutHim));
        // Opened, it is as much down as ready.
        all.set(0, chest::OPEN, Motion::NONE, 1500);
        assert_eq!(won(&all, 1501), Some(Gone::WithoutHim));
        assert_eq!(won(&all, 2000), Some(Gone::WithoutHim));
        let none = Won::default();
        assert_eq!(gone(&all, 1400, "nobody", 64, Some(500), &none), None);
        // A guest who came after it fell is told so, and at once; one whose coming is not
        // known yet is told nothing false.
        assert_eq!(
            gone(&all, 1510, "", 64, Some(1505), &none),
            Some(Gone::BeforeHeCame)
        );
        assert_eq!(gone(&all, 1510, "", 64, None, &none), None);
    }

    #[test]
    fn a_chest_opened_after_a_guest_came_does_not_win_its_room_again() {
        let mut all = two_rooms();
        let mut seen = Won::default();
        let mut won = |all: &Fixtures, tick| {
            seen.step(all);
            gone(all, tick, "", 64, Some(1200), &seen)
        };
        all.set(0, chest::READY, Motion::NONE, 1000);
        assert_eq!(won(&all, 1210), Some(Gone::BeforeHeCame));
        all.set(0, chest::OPEN, Motion::NONE, 1500);
        for tick in [1501, 1600, 2000] {
            assert_eq!(won(&all, tick), Some(Gone::BeforeHeCame), "{tick}");
        }
        all.set(0, chest::GUARDED, Motion::NONE, 3000);
        assert_eq!(won(&all, 3001), None);
        all.set(0, chest::READY, Motion::NONE, 4000);
        assert_eq!(won(&all, 4100), None);
        assert_eq!(won(&all, 4400), Some(Gone::WithoutHim));
    }

    #[test]
    fn the_way_out_is_the_map_s_goal_to_another_zone() {
        let goal = |key: &str, x: f32| gm_bsp::Goal {
            key: key.into(),
            origin: Vec3::new(x, 0.0, 0.0),
        };
        let marks = HudMarks {
            goals: vec![goal("warden", 900.0), goal("to:town", -2000.0)],
            ..HudMarks::default()
        };
        let out = way_out(&marks, Vec3::new(1000.0, 0.0, 0.0)).unwrap();
        assert_eq!(
            (out.at.x, out.name.as_str(), out.dist),
            (-2000.0, "Town", 3000.0)
        );
        assert!(way_out(&HudMarks::default(), Vec3::ZERO).is_none());
    }

    #[test]
    fn a_key_lands_once_and_goes_with_its_door() {
        let mut keys = Keys::default();
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        keys.step(&[], at(0));
        assert!(keys.0.is_empty());
        keys.step(&[2], at(100));
        keys.step(&[2], at(900));
        assert_eq!(keys.0, [(2, at(100), None)]);
        keys.step(&[], at(1000));
        keys.step(&[], at(1200));
        assert_eq!(keys.0, [(2, at(100), Some(at(1000)))]);
        keys.step(&[], at(1300));
        assert!(keys.0.is_empty());
    }
}
