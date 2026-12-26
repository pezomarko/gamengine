//! The doors and the chests of the map as this client has them (START.md 5, "Doors"): what
//! the zone said of each, handed to the prediction; what is solid to everything else that
//! asks for a wall; their models on their hinges, by the zone's ticks; the light over a chest
//! that may be opened and at a lock whose key the raid holds; and what `E` does at them.

use super::*;
use crate::fixtures::{self, Point};
use crate::notice::Prompt;
use gm_core::fixture::{FixtureIs, Fixtures, Now, chest, door};
use gm_net::control::FixtureNow;
use gm_words::fixture as said;

#[derive(Default)]
pub(super) struct Doors {
    /// As the zone last said, by their place in the map: the map or the content may come
    /// after it.
    told: Vec<Now>,
    /// The map's light about each, read once.
    lights: Vec<[f32; 3]>,
    /// What is solid of them to the frame's traces, at the own body's tick.
    pub solids: Vec<Aabb>,
}

impl Doors {
    /// Another zone: nothing of the last one's holds.
    pub fn forget(&mut self) {
        *self = Doors::default();
    }
}

fn now_of(n: FixtureNow) -> Now {
    Now {
        state: n.state,
        since: n.since,
        over: n.over,
        ease: n.ease,
    }
}

/// The fixture `E` goes to for feet at `feet`: the nearest in reach that is no open door.
fn at_hand(all: &Fixtures, feet: Vec3) -> Option<usize> {
    let way = |i: usize| all.is(i) == Some(FixtureIs::Door) && all.state(i) == Some(door::OPEN);
    let away = |i: &usize| (feet - all.placed()[*i].origin).truncate().length();
    (0..all.len())
        .filter(|&i| all.in_reach(i, feet) && !way(i))
        .min_by(|a, b| away(a).total_cmp(&away(b)))
}

/// Why `E` at a fixture would be refused, as far as can be known here; the zone decides.
/// `owes`: the washing of the venom is all that is left of its room's fight.
fn why_not(all: &Fixtures, i: usize, tick: u32, owes: bool) -> Option<String> {
    let key = |i: usize| all.placed()[i].key.as_str();
    match all.is(i)? {
        FixtureIs::Door if all.key_held(i, tick) => None,
        FixtureIs::Door => Some(said::locked(all.opened_by(i).map(key))),
        FixtureIs::Chest => match all.state(i)? {
            chest::GUARDED => Some(said::guarded().to_string()),
            chest::READY => owes.then(|| said::wash().to_string()),
            _ => {
                let door = all.placed()[i].opens;
                Some(said::empty(
                    door.filter(|&d| all.key_held(d, tick)).map(key),
                ))
            }
        },
    }
}

impl App {
    /// The fixtures of the map anew: when the content comes, and when another map is loaded.
    pub(super) fn keep_fixtures(&mut self) {
        self.doors.lights.clear();
        self.doors.solids.clear();
        let Some(o) = self.online.as_mut() else {
            self.doors.told.clear();
            return;
        };
        let (Some(pack), Some(c)) = (&o.pack, &mut o.client) else {
            return;
        };
        let placed = gm_bsp::fixtures::placed(&self.bsp.fixtures(), &pack.fixtures);
        let light = |p: &gm_core::fixture::Placed| crate::scenery::light_at(&self.bsp, p.origin);
        self.doors.lights = placed.iter().map(light).collect();
        if let Some(a) = &mut self.active {
            let models = placed
                .iter()
                .filter_map(|p| pack.fixtures.get(p.kind))
                .flat_map(fixtures::models);
            a.renderer.scenery.want(&a.gpu, models);
        }
        c.set_fixtures(Fixtures::new(placed, &pack.fixtures));
        c.on_fixtures(&self.doors.told);
        self.doors.solids = c.fixtures().solids_at(c.zone_tick());
    }

    /// `FromZone::Fixtures`: all of them, to an arrival and when the place is made new.
    pub(super) fn on_fixtures(&mut self, all: Vec<FixtureNow>) {
        self.doors.told = all.into_iter().map(now_of).collect();
        if let Some(c) = self.online.as_mut().and_then(|o| o.client.as_mut()) {
            c.on_fixtures(&self.doors.told);
        }
    }

    /// `FromZone::Fixture`: one of them changed, or begins to.
    pub(super) fn on_fixture(&mut self, index: u8, now: FixtureNow) {
        let (index, now) = (index as usize, now_of(now));
        if let Some(told) = self.doors.told.get_mut(index) {
            *told = now;
        }
        if let Some(c) = self.online.as_mut().and_then(|o| o.client.as_mut()) {
            c.on_fixture(index, now);
        }
    }

    /// Once a frame, when the own body has moved: what is solid of them where it is now. A
    /// door that has opened is a way: whoever walks by a click finds it.
    pub(super) fn settle_doors(&mut self) {
        let Some(c) = self.online.as_ref().and_then(|o| o.client.as_ref()) else {
            return;
        };
        let solids = c.fixtures().solids_at(c.zone_tick());
        if solids != self.doors.solids {
            self.doors.solids = solids;
            self.rpg.forget_ways();
        }
    }

    /// Their models where the zone has them at the tick the frame shows (`at`), and their
    /// lights.
    pub(super) fn draw_doors(&mut self, at: f64, camera: Vec3) {
        let Some(o) = self.online.as_ref() else {
            return;
        };
        let (Some(pack), Some(c), Some(a)) = (&o.pack, &o.client, &mut self.active) else {
            return;
        };
        let (all, time) = (c.fixtures(), self.clock.started.elapsed().as_secs_f32());
        let (tick, sub) = (at.floor() as u32, at.fract() as f32);
        for (i, p) in all.placed().iter().enumerate() {
            let Some(kind) = pack.fixtures.get(p.kind) else {
                continue;
            };
            let light = self.doors.lights.get(i).copied().unwrap_or([1.0; 3]);
            let turn = |part| all.part(kind, i, part, tick, sub);
            fixtures::stand(kind, p, turn, |model, at| {
                a.renderer.scenery.thing(&a.gpu, model, at, light);
            });
            let fx = &mut self.scene.fx;
            let ink = fixtures::ink(pack, all, i);
            match (all.is(i), all.state(i)) {
                (Some(FixtureIs::Chest), Some(chest::READY)) => {
                    fixtures::beckon(fx, p, ink, (time, camera));
                }
                (Some(FixtureIs::Door), _) if fixtures::to_unlock(all, i, tick) => {
                    fixtures::answer(fx, p, ink, (time, camera));
                }
                _ => {}
            }
        }
    }

    /// A named point of a fixture in the world: what a scene aims at.
    #[allow(dead_code)] // The scenes' player asks (docs/SCENES.md 7).
    pub(super) fn fixture_point(&self, index: usize, name: &str) -> Option<Vec3> {
        let c = self.online.as_ref()?.client.as_ref()?;
        let all = c.fixtures();
        let at = Point::named(all.is(index)?, name)?;
        Some(all.placed().get(index)?.to_map(at))
    }

    /// The fixture in reach of the own body, and what `E` does there.
    pub(super) fn fixture_prompt(&self) -> Option<(u8, Prompt)> {
        let o = self.online.as_ref()?;
        let (c, pack) = (o.client.as_ref()?, o.pack.as_ref()?);
        let all = c.fixtures();
        let feet = c.mover.mv.origin + Vec3::Z * Hull::Player.mins().z;
        let i = at_hand(all, feet)?;
        // (While a lid is on its way up there is nothing to press and nothing to refuse.)
        if !all.at_rest(i, c.zone_tick()) {
            return None;
        }
        let p = &all.placed()[i];
        let owes = pack.trials.iter().any(|t| {
            t.encounter == p.encounter && o.hud.part_of(&t.key).is_some_and(|part| part.over)
        });
        let prompt = Prompt {
            action: keys::Action::Use,
            name: String::new(),
            does: said::does(&p.key).to_string(),
            why_not: why_not(all, i, c.zone_tick(), owes),
        };
        Some((i as u8, prompt))
    }

    /// A script's `fixture KEY STATE`: a game master's word to the zone.
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn script_fixture(&mut self, key: &str, state: &str) {
        let all = self.online.as_ref().and_then(|o| o.client.as_ref());
        let op = all.and_then(|c| {
            let all = c.fixtures();
            let fixture = all.named(key)?;
            let state = all.is(fixture)?.state(state)?;
            Some(gm_net::control::GmOp::Fixture {
                fixture: fixture as u8,
                state,
            })
        });
        match op {
            Some(op) => self.gm_act(GmAction::Send(op)),
            None => log::error!("ui-script: no fixture {key} here that can be {state}"),
        }
    }

    /// `E` at a door or a chest: the zone's to answer, a refusal too.
    pub(super) fn use_fixture(&mut self, fixture: u8) {
        if let Some(o) = &mut self.online {
            o.net.send_control(FromClient::Use { fixture });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gm_core::fixture::{FixtureKind, Motion, Placed};

    /// A chest and the door its key is for, 100 apart, the party at -X of the door.
    fn pair() -> Fixtures {
        let kinds = [
            FixtureKind {
                is: FixtureIs::Door,
                opening: [192.0, 160.0],
                reach: 72.0,
                ..Default::default()
            },
            FixtureKind {
                is: FixtureIs::Chest,
                reach: 72.0,
                ..Default::default()
            },
        ];
        let at = |key: &str, kind, y, opens| Placed {
            key: key.into(),
            kind,
            origin: Vec3::new(0.0, y, 0.0),
            scale: 1.0,
            opens,
            ..Default::default()
        };
        let placed = vec![
            at("door_hall", 0, 0.0, None),
            at("chest_gate", 1, 100.0, Some(0)),
        ];
        Fixtures::new(placed, &kinds)
    }

    #[test]
    fn e_goes_to_the_nearest_that_answers_and_the_reason_is_the_zone_s() {
        let mut all = pair();
        let feet = |y| Vec3::new(-20.0, y, 0.0);
        assert_eq!(at_hand(&all, feet(20.0)), Some(0));
        assert_eq!(at_hand(&all, feet(60.0)), Some(1));
        assert_eq!(at_hand(&all, Vec3::new(20.0, -30.0, 0.0)), None, "beyond");
        let why = |all: &Fixtures, i, owes| why_not(all, i, 50, owes);
        let locked = "Locked. Its key lies in the Gate's chest.";
        assert_eq!(why(&all, 0, false).as_deref(), Some(locked));
        assert_eq!(
            why(&all, 1, true).as_deref(),
            Some("Its guards still stand.")
        );
        all.set(1, chest::READY, Motion::NONE, 10);
        assert_eq!(why(&all, 1, false), None);
        let wash = "Wash the venom off at the shrine first.";
        assert_eq!(why(&all, 1, true).as_deref(), Some(wash));
        all.set(1, chest::OPEN, Motion::NONE, 20);
        assert_eq!(why(&all, 0, false), None);
        let empty = "It is empty. The Hall's key is the raid's.";
        assert_eq!(why(&all, 1, false).as_deref(), Some(empty));
        all.set(0, door::OPEN, Motion::NONE, 30);
        assert_eq!(why(&all, 1, false).as_deref(), Some("It is empty."));
        // An open door is a way, and takes no press from the chest beside it.
        assert_eq!(at_hand(&all, feet(20.0)), None);
        assert_eq!(at_hand(&all, feet(45.0)), Some(1));
    }
}
