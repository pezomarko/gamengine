//! Lent in the valley (COMPANIONS.md 3.4): on land a zone lends its recruits only while a
//! commander's body stands in a zone of the land that `--lend-in` names (Monastery Valley),
//! and lets them go once it stands outside every one of them farther than [`LEND_MARGIN`]
//! from its line and no fight holds the squad. Its hires are never let go by this. On a map,
//! and on land with no `--lend-in`, the recruits are lent at the arrival as before.

use glam::Vec3;
use gm_core::sim::Driver;
use gm_core::vocab::EntityId;
use tracing::info;

use super::Run;

/// How far outside every lending zone's line a commander's body stands before its lent
/// recruits go: 1,024 units (32 m), three seconds and more of a run (306 units a second) and
/// three checks, so that a walker along the line never loses and regains its squad unless it
/// walks away (COMPANIONS.md 3.4).
pub const LEND_MARGIN: f32 = 1024.0;

/// Where a body stands, for the lending.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Lending {
    /// Inside a lending zone (or anywhere, where the zone lends everywhere).
    In,
    /// Outside every lending zone, within [`LEND_MARGIN`] of one's line.
    Near,
    /// Outside every lending zone, farther than [`LEND_MARGIN`] from each.
    Out,
}

impl Run {
    /// Whether the zone lends by place: on land, with recruits to lend and `--lend-in`.
    pub(super) fn lends_by_place(&self) -> bool {
        self.world.land().is_some()
            && self.cfg.squads
            && !self.cfg.recruits.is_empty()
            && !self.cfg.lend_in.is_empty()
    }

    /// Where `at` stands for the lending: [`Lending::In`] wherever the zone does not lend by
    /// place.
    pub(super) fn lending_at(&self, at: Vec3) -> Lending {
        let Some(land) = self.world.land().filter(|_| self.lends_by_place()) else {
            return Lending::In;
        };
        let mut near = false;
        for z in land
            .zones()
            .iter()
            .filter(|z| self.cfg.lend_in.contains(&z.key))
        {
            if z.holds(at.x, at.y) {
                return Lending::In;
            }
            near |= z.distance(at.x, at.y) <= f64::from(LEND_MARGIN);
        }
        if near { Lending::Near } else { Lending::Out }
    }

    /// Whether `id` may be lent the recruits by its journey: it has passed every trial of
    /// `--lend-after` (`rite` on the journey's stack: bound), or the zone has no reading of it
    /// (no hub).
    pub(super) fn may_borrow(&self, id: EntityId) -> bool {
        self.cfg.lend_after.is_empty()
            || self.hub_slots.get(&id).is_none_or(|slot| {
                (self.cfg.lend_after.iter()).all(|t| slot.journey.passed.contains(t))
            })
    }

    /// The zone's `--recruits`, in their order, into the slots `id`'s hires left empty
    /// (COMPANIONS.md 3.2). How many were lent.
    pub(super) fn lend_recruits(&mut self, id: EntityId) -> usize {
        let mut lent = 0;
        for preset in self.cfg.recruits.clone() {
            let Some(build) = self.zone.content.build(&preset).cloned() else {
                continue;
            };
            let spec = gm_ai::director::CompanionSpec {
                name: super::recruit_name(&preset),
                build,
                recruit: true,
                hire: None,
            };
            let walled = super::fixtures::walled(&self.world, &self.fixed);
            if self
                .director
                .add_companion(&mut self.zone, &walled, id, spec)
                .is_some()
            {
                lent += 1;
            }
        }
        if lent > 0 {
            info!(entity = id, recruits = lent, "lent the recruits");
        }
        lent
    }

    /// Once a second, where the zone lends by place: every commander's body (a body a client
    /// drives) is lent the recruits when it stands in a lending zone and has none, and its
    /// recruits go when it stands past the margin outside and no fight holds it or its squad
    /// (`Director::engaged`). A body that is down is asked when it is up.
    pub(super) fn lend_by_place(&mut self) {
        if !self.scheduler.tick().is_multiple_of(self.rate.hz() as u64) || !self.lends_by_place() {
            return;
        }
        let commanders: Vec<(EntityId, Vec3)> = self
            .zone
            .players()
            .filter(|p| p.alive && p.driver == Driver::Client && p.commander == 0)
            .map(|p| (p.id, p.mover.mv.origin))
            .collect();
        for (id, at) in commanders {
            self.lend_or_let_go(id, at);
        }
    }

    /// [`Run::lend_by_place`] for one commander standing at `at`.
    pub(super) fn lend_or_let_go(&mut self, id: EntityId, at: Vec3) {
        let lent = self.director.has_recruits(id);
        match self.lending_at(at) {
            Lending::In if !lent && self.may_borrow(id) => {
                self.lend_recruits(id);
            }
            Lending::Out if lent && !self.director.engaged(id) => {
                let n = self.director.dismiss_recruits(&mut self.zone, id);
                info!(entity = id, recruits = n, "let the lent recruits go");
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zone::rest::tests::{a_body, kill, land_with_zones, rise};
    use crate::{ZoneConfig, ZoneWorld};
    use gm_ai::director::CompanionSpec;
    use gm_net::transport::{Identity, server_config};
    use std::sync::Arc;

    const LINE: f32 = 4096.0;

    /// A level land of 8,192 units a side: Monastery Valley its west half, Lake Country its
    /// east; a rest place in each (`r1` at 2,000, 2,000; `r2` at 6,000, 6,000).
    fn two_zones(name: &str) -> ZoneWorld {
        let zone = |key: &str, x0: i32, x1: i32| gm_land::regions::Zone {
            key: key.to_string(),
            outline: vec![[x0, 0], [x1, 0], [x1, 8192], [x0, 8192]],
            air: Vec::new(),
        };
        let zones = vec![
            zone("monastery_valley", 0, LINE as i32),
            zone("lake_country", LINE as i32, 8192),
        ];
        land_with_zones(name, zones, |spawn| {
            [
                spawn([1000, 1000], 0, "\"first\" \"1\""),
                spawn([2000, 2000], 90, "\"rest\" \"r1\""),
                spawn([6000, 6000], 180, "\"rest\" \"r2\""),
            ]
            .concat()
        })
    }

    /// A wild zone on `two_zones` that lends the Dungeon's three in Monastery Valley.
    fn a_lending_run(name: &str) -> Run {
        a_lending_run_after(name, &[])
    }

    /// [`a_lending_run`] that lends only past the trials `after` (`--lend-after`).
    fn a_lending_run_after(name: &str, after: &[&str]) -> Run {
        let identity = Identity::generate(&["localhost"]).unwrap();
        let endpoint = quinn::Endpoint::server(
            server_config(&identity).unwrap(),
            "127.0.0.1:0".parse().unwrap(),
        )
        .unwrap();
        let cfg = ZoneConfig {
            wild: true,
            squads: true,
            recruits: ["ironclad", "mender", "frostweaver"]
                .map(String::from)
                .to_vec(),
            lend_in: vec!["monastery_valley".into()],
            lend_after: after.iter().map(|t| t.to_string()).collect(),
            ..ZoneConfig::default()
        };
        Run::start(cfg, Arc::new(two_zones(name)), endpoint, None)
    }

    /// The commander's squad: (recruits, hires), and every member's body is in the zone.
    fn squad(run: &Run, id: EntityId) -> (usize, usize) {
        let members = run.director.squad(id);
        assert!(members.iter().all(|m| run.zone.player(m.id).is_some()));
        let recruits = members.iter().filter(|m| m.recruit).count();
        (recruits, members.len() - recruits)
    }

    /// The once-a-second check with the body put at `x` (on the line's y of 4,000).
    fn walk_to(run: &mut Run, id: EntityId, x: f32) -> (usize, usize) {
        let at = Vec3::new(x, 4000.0, 40.0);
        run.zone.player_mut(id).unwrap().mover.mv.origin = at;
        run.lend_or_let_go(id, at);
        squad(run, id)
    }

    /// Walked in from Lake Country, lent; along the line, in and out within the margin, lent
    /// once and kept; past the margin, gone, the hire kept; back in, lent again once.
    #[tokio::test]
    async fn lent_in_the_valley_let_go_past_the_margin_hires_kept() {
        let mut run = a_lending_run("lend-walk");
        let id = a_body(&mut run, Vec3::new(6000.0, 4000.0, 40.0));
        let walled = crate::zone::fixtures::walled(&run.world, &run.fixed);
        let hire = CompanionSpec {
            name: "Hired".into(),
            build: run.zone.content.build("blade").unwrap().clone(),
            recruit: false,
            hire: Some(7),
        };
        run.director
            .add_companion(&mut run.zone, &walled, id, hire)
            .expect("a slot");
        // An arrival in Lake Country is lent nothing; its hire comes along.
        run.raise_squad(id, Vec::new());
        assert_eq!(squad(&run, id), (0, 1), "in Lake Country");
        assert_eq!(walk_to(&mut run, id, 6000.0), (0, 1));
        // Walked in: the two slots the hire left are lent (ironclad and mender).
        assert_eq!(walk_to(&mut run, id, LINE - 200.0), (2, 1), "walked in");
        // Along the line, in and out within the margin: kept, never twice.
        for x in [
            LINE + 300.0,
            LINE - 100.0,
            LINE + LEND_MARGIN - 64.0,
            LINE - 10.0,
        ] {
            assert_eq!(walk_to(&mut run, id, x), (2, 1), "along the line at {x}");
        }
        // Past the margin: the recruits go, the hire stays.
        assert_eq!(
            walk_to(&mut run, id, LINE + LEND_MARGIN + 64.0),
            (0, 1),
            "past the margin"
        );
        assert_eq!(
            walk_to(&mut run, id, LINE + 400.0),
            (0, 1),
            "within it, out"
        );
        // Back in: lent again, once.
        assert_eq!(walk_to(&mut run, id, 2000.0), (2, 1), "back in");
        assert_eq!(walk_to(&mut run, id, 2100.0), (2, 1), "and no more");
    }

    /// An arrival in the valley is lent at once (the Dungeon's three: no hire, three slots); a
    /// commander that falls there and gets up at the valley's rest place has its squad, not
    /// twice; one whose session ends takes the squad with it.
    #[tokio::test]
    async fn an_arrival_a_fall_and_a_leaving_in_the_valley() {
        let mut run = a_lending_run("lend-fall");
        let id = a_body(&mut run, Vec3::new(3000.0, 3000.0, 40.0));
        run.raise_squad(id, Vec::new());
        assert_eq!(squad(&run, id), (3, 0), "lent at the arrival");
        kill(&mut run, id);
        let (_, at, _) = rise(&mut run, id);
        println!("got up at {at}");
        assert_eq!(run.lending_at(at), Lending::In, "the valley's rest place");
        run.lend_or_let_go(id, at);
        assert_eq!(squad(&run, id), (3, 0), "its squad, once");
        let bodies: Vec<EntityId> = run.director.squad(id).iter().map(|m| m.id).collect();
        run.on_leave(id);
        assert!(run.director.squad(id).is_empty(), "the squad left with it");
        assert!(bodies.iter().all(|b| run.zone.player(*b).is_none()));
    }

    /// With `--lend-after rite` (the journey's stack: a bound character) a commander whose
    /// journey has not passed the Rite is lent nothing in the valley, past the Yard neither;
    /// once its reading holds the Rite it is lent at the next check. With `--lend-after yard`
    /// (the switch is general) the Yard is enough.
    #[tokio::test]
    async fn the_journey_says_who_is_lent() {
        use crate::zone::practice::tests::a_yard;
        use gm_core::vocab::Mode;
        for (after, lent_past_yard) in [("rite", false), ("yard", true)] {
            let mut run = a_lending_run_after(&format!("lend-after-{after}"), &[after]);
            let id = a_body(&mut run, Vec3::new(3000.0, 3000.0, 40.0));
            let (mut yard, in_yard) = a_yard(false, "soldier", Mode::Action, "starter_sword");
            let mut slot = yard.hub_slots.remove(&in_yard).unwrap();
            slot.journey.passed = vec!["arrival".into()];
            run.hub_slots.insert(id, slot);
            run.raise_squad(id, Vec::new());
            assert_eq!(
                squad(&run, id),
                (0, 0),
                "{after}: a newcomer at its arrival"
            );
            let at = Vec3::new(3000.0, 3000.0, 40.0);
            run.hub_slots
                .get_mut(&id)
                .unwrap()
                .journey
                .passed
                .push("yard".into());
            run.lend_or_let_go(id, at);
            let past_yard = if lent_past_yard { 3 } else { 0 };
            assert_eq!(squad(&run, id), (past_yard, 0), "{after}: past the Yard");
            let journey = &mut run.hub_slots.get_mut(&id).unwrap().journey;
            journey
                .passed
                .extend(["gate", "hall", "antechamber", "warden", "rite"].map(String::from));
            journey.bound = true;
            run.lend_or_let_go(id, at);
            assert_eq!(squad(&run, id), (3, 0), "{after}: bound");
        }
    }

    /// Inside the valley a body is in; outside it, within the margin of its line near, past
    /// it out (Lake Country beyond its first 32 m).
    #[tokio::test]
    async fn where_the_land_lends() {
        let run = a_lending_run("lend-where");
        let at = |x: f32| run.lending_at(Vec3::new(x, 4000.0, 40.0));
        assert_eq!(at(100.0), Lending::In);
        assert_eq!(at(LINE + LEND_MARGIN - 1.0), Lending::Near);
        assert_eq!(at(LINE + LEND_MARGIN + 1.0), Lending::Out);
        assert_eq!(at(8000.0), Lending::Out);
    }
}
