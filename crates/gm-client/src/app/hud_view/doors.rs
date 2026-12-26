use super::*;
use gm_core::fixture::{FixtureIs, Fixtures, chest, door};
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

/// The fight of `encounter` is won in this raid, and has been for five seconds (the pass of
/// one who took part is written by then): who still has it before him waits for a dungeon
/// made new.
pub(super) fn won_without_him(all: &Fixtures, tick: u32, encounter: &str, second: u32) -> bool {
    let its =
        |i: &usize| all.is(*i) == Some(FixtureIs::Chest) && all.placed()[*i].encounter == encounter;
    let Some(chest) = (0..all.len()).find(its) else {
        return false;
    };
    let now = all.now()[chest];
    now.state != chest::GUARDED && gm_core::sim::tick_delta(tick, now.since) > 5 * second as i32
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
    /// Before the HUD's facts are read: which keys the raid holds.
    pub(in crate::app) fn hud_keys(&mut self) {
        let o = self;
        let Some(c) = &o.client else { return };
        let (all, tick) = (c.fixtures(), c.zone_tick());
        let held = (0..all.len()).filter(|&i| crate::fixtures::to_unlock(all, i, tick));
        let held: Vec<usize> = held.collect();
        o.hud.keys.step(&held, Instant::now());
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

    #[test]
    fn a_room_won_is_told_to_who_has_it_before_him_still() {
        let mut all = two_rooms();
        let won = |all: &Fixtures, tick| won_without_him(all, tick, "", 64);
        assert!(!won(&all, 1000));
        all.set(0, chest::READY, Motion::NONE, 1000);
        assert!(!won(&all, 1100), "the pass is on its way");
        assert!(won(&all, 1400));
        assert!(!won_without_him(&all, 1400, "nobody", 64));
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
