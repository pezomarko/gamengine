//! Lent in the valley (COMPANIONS.md 3.4): on land a zone lends its recruits only while a
//! commander's body stands in a zone of the land that `--lend-in` names (Monastery Valley),
//! and lets them go once it stands outside every one of them farther than [`LEND_MARGIN`]
//! from its line and no fight holds the squad. Its hires are never let go by this. On a map,
//! and on land with no `--lend-in`, the recruits are lent at the arrival as before.
//!
//! With `--lend-most N` (2026-12-27; the journey's stack: 32) at most N squads are lent at
//! once: a commander who comes while N are out is lent nothing, is told so once, and waits;
//! when a squad frees, the first who came and still stands in a lending zone is lent
//! (COMPANIONS.md 3.4). While somebody waits, a commander whose player has done nothing for
//! `lend_idle` (three minutes) is let go of its recruits and told so, and is asked again once
//! he plays (review RV14, finding 2). One with no slot free is not asked, and a body whose
//! client has gone on to another zone is passed over (findings 3 and 4).

use glam::Vec3;
use gm_core::sim::Driver;
use gm_core::vocab::EntityId;
use tokio::time::Instant;
use tracing::info;

use super::Run;
use super::words::{W, w};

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

    /// How many commanders have the zone's recruits lent now.
    pub(super) fn lent_out(&self) -> usize {
        self.zone
            .players()
            .filter(|p| p.commander == 0 && self.director.has_recruits(p.id))
            .count()
    }

    /// Whether `id`, who may borrow where it stands, is lent now under `--lend-most`: fewer
    /// squads than that are out, and nobody who came before it waits on its feet. If not, it
    /// waits in the order it came and is told so once. Without a bound, always. One with no
    /// slot free for a recruit is neither lent nor waits (review RV14, finding 3: it was put
    /// in the line, asked first when a squad freed, lent nothing, and told again each time).
    pub(super) fn lend_or_wait(&mut self, id: EntityId) -> bool {
        let Some(most) = self.cfg.lend_most else {
            return true;
        };
        if !self.has_slot(id) {
            return false;
        }
        let up = |w: EntityId| self.zone.player(w).is_some_and(|p| p.alive);
        let before = (self.lend_waiting.iter())
            .take_while(|&&w| w != id)
            .any(|&w| up(w));
        if self.lent_out() < most && !before {
            self.lend_waiting.retain(|&w| w != id);
            return true;
        }
        if !self.lend_waiting.contains(&id) {
            self.lend_waiting.push(id);
            info!(entity = id, most, "the recruits are all out: waits");
            if let Some(s) = self.sessions.get(&id) {
                super::zone_line(s, w(W::SaidLendAllOutText));
            }
        }
        false
    }

    /// Whether `id` still waits for a squad: here, in a lending zone, lent none, allowed, with
    /// a slot to lend into, and its client not gone on to another zone.
    fn still_waits(&self, id: EntityId) -> bool {
        self.zone.player(id).is_some_and(|p| {
            self.lending_at(p.mover.mv.origin) == Lending::In
                && !self.director.has_recruits(id)
                && self.may_borrow(id)
                && self.has_slot(id)
                && !self.gone_on(id)
        })
    }

    /// Whether a slot of `id`'s squad is free for a recruit (COMPANIONS.md 3.2): one whose
    /// slots are all its hires' is lent nothing, so it is not asked and does not wait.
    fn has_slot(&self, id: EntityId) -> bool {
        self.director.squad(id).len() < self.director.capacity(&self.zone, id)
    }

    /// Whether `id`'s client has gone on to another zone (a ghost, HUB.md 3.3): its body is
    /// here for up to ten seconds more and is lent nothing.
    fn gone_on(&self, id: EntityId) -> bool {
        (self.hub_slots.get(&id)).is_some_and(|slot| slot.ghost_since.is_some())
    }

    /// Whether `id` was let go of its recruits for doing nothing and has not played since.
    /// The first frame of its player's that differs ends it: it is asked again as one who
    /// has just come, so in a full valley it joins the line's end.
    fn idles(&mut self, id: EntityId) -> bool {
        let Some(&since) = self.lend_idled.get(&id) else {
            return false;
        };
        let played = self.sessions.get(&id).map(|s| s.played_at);
        if played.is_none_or(|at| at > since) {
            self.lend_idled.remove(&id);
            return false;
        }
        true
    }

    /// With `--lend-most`, while somebody on its feet waits in the line: the commanders whose
    /// players have done nothing for `lend_idle` (the session's clock of play, which the
    /// raid's idle rule reads: a client sends a frame every tick, keys or none, so a window
    /// left open is never quiet) are let go of their recruits, the longest idle first, one
    /// for each who waits, and told so. A fight is finished first (`Director::engaged`), as
    /// at the line. Its hires stay.
    pub(super) fn let_idle_go(&mut self, now: Instant) {
        if self.cfg.lend_most.is_none() {
            return;
        }
        self.lend_idled
            .retain(|id, _| self.zone.player(*id).is_some());
        let up = |w: &&EntityId| self.zone.player(**w).is_some_and(|p| p.alive);
        let waits = self.lend_waiting.iter().filter(up).count();
        if waits == 0 {
            return;
        }
        let idle = self.cfg.lend_idle;
        let mut idlers: Vec<(Instant, EntityId)> = self
            .zone
            .players()
            .filter(|p| p.alive && p.driver == Driver::Client && p.commander == 0)
            .filter(|p| self.director.has_recruits(p.id) && !self.director.engaged(p.id))
            .filter_map(|p| self.sessions.get(&p.id).map(|s| (s.played_at, p.id)))
            .filter(|(played, _)| now.saturating_duration_since(*played) >= idle)
            .collect();
        idlers.sort();
        for (_, id) in idlers.into_iter().take(waits) {
            let n = self.director.dismiss_recruits(&mut self.zone, id);
            self.lend_idled.insert(id, now);
            info!(
                entity = id,
                recruits = n,
                "does nothing while others wait: let the lent recruits go"
            );
            if let Some(s) = self.sessions.get(&id) {
                super::zone_line(s, w(W::SaidLendIdleText));
            }
        }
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
        let mut commanders: Vec<(EntityId, Vec3)> = self
            .zone
            .players()
            .filter(|p| p.alive && p.driver == Driver::Client && p.commander == 0)
            .filter(|p| !self.gone_on(p.id))
            .map(|p| (p.id, p.mover.mv.origin))
            .collect();
        // Whoever waits for a squad (`--lend-most`) and no longer does (gone, out of the
        // lending zones, lent) leaves the line; those left are asked first, in its order.
        let waiting = std::mem::take(&mut self.lend_waiting);
        self.lend_waiting = waiting
            .into_iter()
            .filter(|&w| self.still_waits(w))
            .collect();
        self.let_idle_go(Instant::now());
        let place = |id: &EntityId| {
            (self.lend_waiting.iter())
                .position(|w| w == id)
                .unwrap_or(usize::MAX)
        };
        commanders.sort_by_key(|(id, _)| place(id));
        for (id, at) in commanders {
            self.lend_or_let_go(id, at);
        }
    }

    /// [`Run::lend_by_place`] for one commander standing at `at`.
    pub(super) fn lend_or_let_go(&mut self, id: EntityId, at: Vec3) {
        let lent = self.director.has_recruits(id);
        match self.lending_at(at) {
            Lending::In
                if !lent && self.may_borrow(id) && !self.idles(id) && self.lend_or_wait(id) =>
            {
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
    use std::time::Duration;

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
        a_lending_run_with(name, after, None)
    }

    /// [`a_lending_run_after`], lending at most `most` squads at once (`--lend-most`).
    fn a_lending_run_with(name: &str, after: &[&str], most: Option<usize>) -> Run {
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
            lend_most: most,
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

    /// With `--lend-most 2`: the first two commanders in the valley are lent; a third who comes
    /// is lent nothing and waits (told once), and a fourth after it; the check once a second
    /// changes nothing while both squads are out. When one walks out past the margin, the next
    /// check lends the third, who came first, and not the fourth; one who walks out while it
    /// waits leaves the line, and is lent when it comes back and a squad is free.
    #[tokio::test]
    async fn the_valley_lends_at_most_n_squads_and_the_next_waits_its_turn() {
        let mut run = a_lending_run_with("lend-most", &[], Some(2));
        let [a, b, c, d] =
            [1000.0, 1500.0, 2000.0, 2500.0].map(|x| a_body(&mut run, Vec3::new(x, 3000.0, 40.0)));
        let lent = |run: &Run| [a, b, c, d].map(|id| squad(run, id).0);
        for id in [a, b, c, d] {
            run.raise_squad(id, Vec::new());
        }
        assert_eq!(lent(&run), [3, 3, 0, 0], "two lent at their arrival");
        assert_eq!(
            run.lend_waiting,
            [c, d],
            "the others wait, in the order they came"
        );
        run.lend_by_place();
        assert_eq!(lent(&run), [3, 3, 0, 0], "nothing freed");
        assert_eq!(run.lend_waiting, [c, d]);
        // `a` walks out of the valley: its squad goes, and the first who waits is lent.
        assert_eq!(walk_to(&mut run, a, LINE + LEND_MARGIN + 64.0), (0, 0));
        run.lend_by_place();
        assert_eq!(lent(&run), [0, 3, 3, 0], "the first who came");
        assert_eq!(run.lend_waiting, [d]);
        // `d` walks out while it waits: it leaves the line. `b` walks out too; `d` comes
        // back and is lent at once, a squad being free.
        assert_eq!(walk_to(&mut run, d, LINE + 400.0), (0, 0));
        run.lend_by_place();
        assert!(
            run.lend_waiting.is_empty(),
            "out of the valley, out of the line"
        );
        assert_eq!(walk_to(&mut run, b, LINE + LEND_MARGIN + 64.0), (0, 0));
        assert_eq!(
            walk_to(&mut run, d, 2500.0),
            (3, 0),
            "back in, a squad free"
        );
        assert_eq!(run.lent_out(), 2);
        // No bound without the switch: all four are lent.
        let mut free = a_lending_run("lend-most-none");
        let ids =
            [1000.0, 1500.0, 2000.0, 2500.0].map(|x| a_body(&mut free, Vec3::new(x, 3000.0, 40.0)));
        for id in ids {
            free.raise_squad(id, Vec::new());
        }
        assert_eq!(free.lent_out(), 4);
        assert!(free.lend_waiting.is_empty());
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

    /// The line, and how many squads are out.
    fn line(run: &Run) -> (Vec<EntityId>, usize) {
        (run.lend_waiting.clone(), run.lent_out())
    }

    /// A session for the body `id`, its player's last play at `played`: what the zone said
    /// to it comes out of the receiver.
    async fn a_session(
        run: &mut Run,
        id: EntityId,
        played: Instant,
    ) -> tokio::sync::mpsc::Receiver<gm_net::control::FromZone> {
        let (link, endpoints, ours) = crate::zone::snapshot::tests::a_link().await;
        let (control, said_to) = tokio::sync::mpsc::channel(64);
        let mut session = crate::session::Session::new(id, format!("p{id}"), link, control);
        session.played_at = played;
        run.sessions.insert(id, session);
        // The link's ends live as long as the test does.
        std::mem::forget((endpoints, ours));
        said_to
    }

    /// The zone's lines said to a session since the last asking.
    fn lines(said_to: &mut tokio::sync::mpsc::Receiver<gm_net::control::FromZone>) -> Vec<String> {
        std::iter::from_fn(|| said_to.try_recv().ok())
            .filter_map(|m| match m {
                gm_net::control::FromZone::ChatFrom { from: 0, text } => Some(text),
                _ => None,
            })
            .collect()
    }

    /// Review RV14, finding 3 (its harness `rv14_a_commander_with_no_slot_free_and_the_line`):
    /// with `--lend-most 1` a commander whose three slots are its hires' comes to a full
    /// valley. It is not put in the line and never asked, round after round; the next who
    /// waits is lent when the squad frees.
    #[tokio::test]
    async fn a_commander_with_no_slot_free_neither_waits_nor_is_asked() {
        let mut run = a_lending_run_with("lend-hires", &[], Some(1));
        let [a, h, c] =
            [1000.0, 1500.0, 2000.0].map(|x| a_body(&mut run, Vec3::new(x, 3000.0, 40.0)));
        for k in 0..3 {
            let walled = crate::zone::fixtures::walled(&run.world, &run.fixed);
            let hire = CompanionSpec {
                name: format!("Hired {k}"),
                build: run.zone.content.build("blade").unwrap().clone(),
                recruit: false,
                hire: Some(7 + k),
            };
            let got = run.director.add_companion(&mut run.zone, &walled, h, hire);
            assert!(got.is_some(), "hire {k}");
        }
        for id in [a, h, c] {
            run.raise_squad(id, Vec::new());
        }
        assert_eq!(squad(&run, h), (0, 3));
        assert_eq!(line(&run), (vec![c], 1), "the one with a slot waits, alone");
        for round in 0..3 {
            // `a` walks out past the margin: its squad goes, and `c` is lent at the check.
            walk_to(&mut run, a, LINE + LEND_MARGIN + 64.0);
            run.lend_by_place();
            assert_eq!(squad(&run, c), (3, 0), "round {round}");
            assert_eq!(squad(&run, h), (0, 3), "round {round}");
            assert_eq!(line(&run), (vec![], 1), "round {round}: nobody waits");
            // `a` comes back to a full valley and waits; `c` walks out and `a` is lent.
            walk_to(&mut run, a, 1000.0);
            assert_eq!(line(&run), (vec![a], 1), "round {round}: a waits");
            walk_to(&mut run, c, LINE + LEND_MARGIN + 64.0);
            run.lend_by_place();
            assert_eq!(squad(&run, a), (3, 0), "round {round}");
            walk_to(&mut run, c, 2000.0);
            run.lend_by_place();
            assert_eq!(line(&run), (vec![c], 1), "round {round}: c waits again");
        }
    }

    /// Review RV14, finding 4 (its harness `rv14_the_fallen_and_the_ghost_in_the_line`): a
    /// body whose client has gone on to another zone, first in the line, is passed over
    /// when a squad frees; the commander behind it is lent. A ghost whose way did not open
    /// (it plays on here) is asked again as any other.
    #[tokio::test]
    async fn a_body_whose_client_has_gone_on_is_lent_nothing() {
        use crate::zone::practice::tests::a_yard;
        use gm_core::vocab::Mode;
        let mut run = a_lending_run_with("lend-ghost", &[], Some(1));
        let [a, b, c] =
            [1000.0, 1500.0, 2000.0].map(|x| a_body(&mut run, Vec3::new(x, 3000.0, 40.0)));
        for id in [a, b, c] {
            run.raise_squad(id, Vec::new());
        }
        assert_eq!(line(&run), (vec![b, c], 1));
        let (mut yard, in_yard) = a_yard(false, "soldier", Mode::Action, "starter_sword");
        let mut slot = yard.hub_slots.remove(&in_yard).unwrap();
        slot.ghost_since = Some(Instant::now());
        run.hub_slots.insert(b, slot);
        // `a` walks out: the squad frees, and it is `c`'s, not the ghost's.
        walk_to(&mut run, a, LINE + LEND_MARGIN + 64.0);
        run.lend_by_place();
        assert_eq!(squad(&run, b), (0, 0), "the ghost");
        assert_eq!(squad(&run, c), (3, 0), "the one behind it");
        assert_eq!(line(&run), (vec![], 1), "and the ghost waits no more");
        // Its way did not open: it plays on here, and waits as one who has just come.
        run.hub_slots.get_mut(&b).unwrap().ghost_since = None;
        run.lend_by_place();
        assert_eq!(line(&run), (vec![b], 1));
        // A ghost with a squad free is not lent either.
        run.hub_slots.get_mut(&b).unwrap().ghost_since = Some(Instant::now());
        walk_to(&mut run, c, LINE + LEND_MARGIN + 64.0);
        run.lend_by_place();
        assert_eq!(squad(&run, b), (0, 0));
        assert_eq!(line(&run), (vec![], 0));
    }

    /// Review RV14, finding 2: with `--lend-most 1`, while somebody waits, a commander whose
    /// player has done nothing for `lend_idle` is let go of its recruits and told so, and the
    /// first who waits is lent them at the same check. Nobody waiting, an idle commander
    /// keeps its squad. When the idle one plays again it joins the line's end.
    #[tokio::test]
    async fn an_idle_commander_s_squad_goes_to_the_one_who_waits() {
        let mut run = a_lending_run_with("lend-idle", &[], Some(1));
        let idle = run.cfg.lend_idle;
        let t0 = Instant::now();
        let a = a_body(&mut run, Vec3::new(1000.0, 3000.0, 40.0));
        let mut said_a = a_session(&mut run, a, t0).await;
        run.raise_squad(a, Vec::new());
        assert_eq!(squad(&run, a), (3, 0));
        // Nobody waits: however long it does nothing, it keeps its squad.
        run.let_idle_go(t0 + idle * 10);
        assert_eq!(squad(&run, a), (3, 0), "nobody waits");
        // `b` comes and waits. `a` has not been idle long enough yet.
        let b = a_body(&mut run, Vec3::new(1500.0, 3000.0, 40.0));
        let _said_b = a_session(&mut run, b, t0).await;
        run.raise_squad(b, Vec::new());
        assert_eq!(line(&run), (vec![b], 1));
        run.let_idle_go(t0 + idle - Duration::from_secs(1));
        assert_eq!(squad(&run, a), (3, 0), "a second short of idle");
        assert!(lines(&mut said_a).is_empty());
        // Idle: let go and told; `b` is lent at the next asking, `a` is not asked.
        run.let_idle_go(t0 + idle);
        assert_eq!(squad(&run, a), (0, 0), "idle, and somebody waits");
        assert_eq!(lines(&mut said_a), [w(W::SaidLendIdleText)]);
        for id in [b, a] {
            let at = run.zone.player(id).unwrap().mover.mv.origin;
            run.lend_or_let_go(id, at);
        }
        assert_eq!((squad(&run, a), squad(&run, b)), ((0, 0), (3, 0)));
        assert_eq!(line(&run), (vec![], 1), "the idle one does not wait");
        // It plays again: asked as one who has just come, it waits at the line's end.
        run.sessions.get_mut(&a).unwrap().played_at = t0 + idle + Duration::from_secs(5);
        let at = run.zone.player(a).unwrap().mover.mv.origin;
        run.lend_or_let_go(a, at);
        assert_eq!(line(&run), (vec![a], 1));
        assert_eq!(lines(&mut said_a), [w(W::SaidLendAllOutText)]);
    }
}
