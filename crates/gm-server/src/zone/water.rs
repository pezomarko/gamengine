//! Deep water carries a body back (docs/WORLD.md 2.3): on land a body wades to the waist, and
//! one that stays deeper for longer than a short wade is set down where it last stood dry and
//! told so. The sea, the lake and the river close what the plan says they close, and no wall
//! does it. The rule is the zone's alone: the mover knows no water, so a client predicts a
//! walk into the deep as any walk and takes the setting down as a correction. On a map
//! nothing here is asked.
//!
//! The same look and the same dry place serve a body held on no floor (docs/WORLD.md 4): one
//! that rests in the air, wedged between faces too steep to stand on or pressed against
//! one, is set down where it last stood. Since no face steeper than a floor is climbed on a
//! land, such a body has no way out of its own.

use std::collections::HashMap;

use glam::Vec3;
use gm_core::collide::Aabb;
use gm_core::sim::Spawn;
use gm_core::trace::Hull;
use gm_core::vocab::EntityId;
use gm_land::regions::{bounds, deep_at};
use tracing::info;

use super::Run;
use super::rest::open_ground;
use super::words::{W, w};
use crate::world::ZoneWorld;

/// How often a second the zone looks at its bodies' water: at 379.5 units a second a body
/// runs 3 m between two looks.
const LOOKS_A_SECOND: u64 = 4;

/// A short wade: how long a body may be deep before it is carried back, in the game's time
/// (counted in ticks; a jump into a pool's deep, a slip off a ford).
const WADE_MS: u32 = 1000;

/// A body's client is told why at most this often: one that keeps walking into the sea is
/// set down every second or so, and reads the sentence once in five.
const TOLD_EVERY_MS: u32 = 5000;

/// How long a body may rest on no floor before it is set down where it last stood, in the
/// body's own time: counted in the frames it runs, a tick's worth each, not in the zone's
/// ticks. No jump and no fall rests: the top of a jump is passed in a frame. A body runs no
/// step without a frame, so one whose client is slow to send them (a browser fetching the
/// land before its first step, a phone on a slow line) rests where the zone put it, over
/// the ground and not yet on it; counted in the zone's ticks, it was set down at the
/// nearest rest place three seconds after it entered (2026-12-31, TB-240).
const HELD_MS: u32 = 3000;

/// A body rests when two looks find it less than this apart (units; 4 units a second). One
/// pressed into a face creeps up it at 0.5 to 2.4 units a second, one wedged does not move
/// (its speed grows under gravity and takes it nowhere); the slowest slide down a face, at
/// 70 degrees with forward held into it, goes 12 (review RV15, findings 1 and 2).
const REST_U: f32 = 1.0;

/// What the zone keeps of a body and the water.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Wade {
    /// Its dry place: where it last stood on ground and was not deep, in a zone no gate keeps
    /// it out of.
    pub(super) dry: Option<Vec3>,
    /// The zone's tick at the look that first found it deep; `None` while it is not.
    pub(super) deep_since: Option<u64>,
    /// Where the last look found it, while it was on no floor.
    was: Option<Vec3>,
    /// The frames it had run ([`gm_core::sim::Player::executed_frames`]) at the look that
    /// first found it at rest on no floor; `None` while it stands, moves or is deep.
    pub(super) held_since: Option<u64>,
    /// The zone's tick at which its client was last told the water's sentence.
    told_at: Option<u64>,
}

/// The land's waters as the zone asks them, and each body's wade.
#[derive(Debug, Default)]
pub(super) struct Wading {
    /// Each water's bounds (`gm_land::regions::bounds`), made once.
    bounds: Vec<[i32; 4]>,
    pub(super) bodies: HashMap<EntityId, Wade>,
}

impl Wading {
    pub(super) fn of(world: &ZoneWorld) -> Wading {
        Wading {
            bounds: world.land().map_or(Vec::new(), |l| bounds(l.waters())),
            bodies: HashMap::new(),
        }
    }

    /// Where a body that is deep or held on no floor is saved: its dry place (who leaves the
    /// game in the deep comes back on the strand). `None` for a body that is neither, or has
    /// no dry place.
    pub(super) fn saved(&self, id: EntityId) -> Option<Vec3> {
        let w = self.bodies.get(&id)?;
        w.deep_since.or(w.held_since).and(w.dry)
    }
}

impl Run {
    /// The tick's part: [`LOOKS_A_SECOND`] times a second, [`Run::look_at_water`].
    pub(super) fn deep_water(&mut self) {
        let every = (self.rate.hz() as u64 / LOOKS_A_SECOND).max(1);
        let now = self.scheduler.tick();
        if now.is_multiple_of(every) {
            self.look_at_water(now);
        }
    }

    /// One look, at the zone's tick `now` (docs/WORLD.md 2.3, 4): every living body that is
    /// no ghost and that no scene holds has its dry place remembered where it stands on
    /// ground and is not deep; one found deep at every look for [`WADE_MS`] is carried back,
    /// and so is one found on no floor, where the look before found it, for [`HELD_MS`] of
    /// its own frames.
    pub(super) fn look_at_water(&mut self, now: u64) {
        let Some(land) = self.world.land() else {
            return;
        };
        let waters = land.waters();
        let wade = u64::from(self.rate.ms_to_ticks(WADE_MS));
        let hold = u64::from(self.rate.ms_to_ticks(HELD_MS));
        let (zones, gates, hub_slots) = (land.zones(), land.gates(), &self.hub_slots);
        // Beyond a gate shut to the body: no dry place is taken there, so that this rule and
        // the gates' net (`keep_inside`) never throw a body back and forth.
        let kept_out = |id: EntityId, at: Vec3| {
            let Some(j) = hub_slots.get(&id).map(|s| &s.journey) else {
                return false;
            };
            let keeps = gm_land::gate::keeping(gates, &j.passed, j.bound);
            let kept_in = |z: &&gm_land::regions::Zone| keeps.contains(&z.key.as_str());
            !keeps.is_empty() && !zones.iter().filter(kept_in).any(|z| z.holds(at.x, at.y))
        };
        let wading = &mut self.wading;
        let mut back = Vec::new();
        for p in self.zone.players() {
            let w = wading.bodies.entry(p.id).or_default();
            if !p.alive || p.ghost || p.staged.is_some() {
                (w.deep_since, w.held_since, w.was) = (None, None, None);
                continue;
            }
            let at = p.mover.mv.origin;
            let feet = at.z + p.mover.mv.hull.mins().z;
            if !deep_at(waters, &wading.bounds, at.x, at.y, feet) {
                w.deep_since = None;
                if p.mover.mv.on_ground {
                    (w.held_since, w.was) = (None, None);
                    // (One that has not moved since the last look is asked nothing more.)
                    if w.dry != Some(at) && !kept_out(p.id, at) {
                        w.dry = Some(at);
                    }
                    continue;
                }
                // On no floor: at rest there, or on its way.
                if w.was
                    .replace(at)
                    .is_none_or(|was| was.distance(at) >= REST_U)
                {
                    w.held_since = None;
                    continue;
                }
                let ran = p.executed_frames;
                let since = *w.held_since.get_or_insert(ran);
                if ran.saturating_sub(since) >= hold {
                    back.push((p.id, at, p.mover.yaw, w.dry, W::SaidNoFootingText));
                }
                continue;
            }
            (w.held_since, w.was) = (None, None);
            let since = *w.deep_since.get_or_insert(now);
            if now.saturating_sub(since) >= wade {
                back.push((p.id, at, p.mover.yaw, w.dry, W::SaidDeepWaterText));
            }
        }
        wading
            .bodies
            .retain(|id, _| self.zone.player(*id).is_some());
        for (id, at, yaw, dry, why) in back {
            let Some((to, yaw, how)) = self.set_down_spot(id, at, yaw, dry) else {
                continue;
            };
            info!(
                entity = id,
                from = format_args!("{:.0},{:.0},{:.0}", at.x, at.y, at.z),
                to = format_args!("{:.0},{:.0},{:.0}", to.x, to.y, to.z),
                how,
                "{}",
                if why == W::SaidDeepWaterText {
                    "deep water: carried back"
                } else {
                    "no floor: set down where it last stood"
                }
            );
            self.zone.put_at(id, to, yaw);
            let Some(wade) = self.wading.bodies.get_mut(&id) else {
                continue;
            };
            (wade.deep_since, wade.held_since, wade.was) = (None, None, None);
            let quiet = u64::from(self.rate.ms_to_ticks(TOLD_EVERY_MS));
            if wade
                .told_at
                .is_none_or(|at| now.saturating_sub(at) >= quiet)
                && let Some(s) = self.sessions.get(&id)
            {
                wade.told_at = Some(now);
                super::zone_line(s, w(why));
            }
        }
    }

    /// Where a body carried back from `at` is set down, the way it faces there, and how the
    /// place was found (for the log): its dry place, facing as it faced, when it can stand
    /// there; where another body is in the way, the nearest free spot round it that is not
    /// deep; else, and with no dry place (it arrived deep), the rest place nearest to it,
    /// facing as that place's spawn faces. `None` on a land with no rest place either.
    fn set_down_spot(
        &self,
        id: EntityId,
        at: Vec3,
        yaw: f32,
        dry: Option<Vec3>,
    ) -> Option<(Vec3, f32, &'static str)> {
        let land = self.world.land()?;
        let walled = super::fixtures::walled(&self.world, &self.fixed);
        if let Some(dry) = dry.filter(|d| open_ground(&walled, *d)) {
            let bb = Aabb::around(dry, Hull::Player);
            let taken = |p: &gm_core::sim::Player| p.alive && p.id != id && p.aabb().overlaps(&bb);
            if !self.zone.players().any(taken) {
                return Some((dry, yaw, "dry"));
            }
            let round = [Spawn {
                origin: dry,
                yaw,
                team: 0,
            }];
            let feet = Hull::Player.mins().z;
            let deep = |o: Vec3| deep_at(land.waters(), &self.wading.bounds, o.x, o.y, o.z + feet);
            if let Some((to, yaw)) =
                crate::world::free_spot(&self.zone, &walled, &round, 0).filter(|(to, _)| !deep(*to))
            {
                return Some((to, yaw, "beside"));
            }
        }
        let (to, yaw, _) = self.rest_spot(at)?;
        Some((to, yaw, "rest"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zone::rest::tests::{a_body, a_run, kill};
    use gm_land::file::TileData;
    use gm_land::regions::{WAIST, Water, Zone};
    use gm_land::{Roof, Solid, Source, Tile};

    /// A level land of 8,192 units a side, its ground at 0. West of x 4,096 it is dry but
    /// for a ford (x 1,000 to 1,400, y 1,000 to 3,000: water 20 over the ground). East of it
    /// stands the sea, 100 over the ground, a jetty in it from the strand to x 4,600 (y 1,900
    /// to 2,100, its top 10 under the level) and a sunk slab beyond it (x 5,000 to 5,200,
    /// its top 60 under). Two zones meet at x 4,096; rest places `r1` at (2000, 2000) and
    /// `r2` at (3000, 6000); a gate at the line keeps the unbound in the western zone.
    fn a_shore(name: &str, gate: bool) -> ZoneWorld {
        let dir = std::env::temp_dir().join(format!("gm-water-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let tiles = [[0, 0], [1, 0], [0, 1], [1, 1]]
            .map(|at| (Tile::flat(at, 4096, 64, 0).unwrap(), TileData::default()))
            .to_vec();
        let water = |key: &str, level: i32, x: [i32; 2], y: [i32; 2]| Water {
            key: key.into(),
            level: level * 4,
            outline: vec![[x[0], y[0]], [x[1], y[0]], [x[1], y[1]], [x[0], y[1]]],
        };
        let slab = |x: [i32; 2], y: [i32; 2], top: i32| Solid {
            at: [x[0], y[0], 0],
            corners: vec![
                [0, 0],
                [(x[1] - x[0]) * 4, 0],
                [(x[1] - x[0]) * 4, (y[1] - y[0]) * 4],
                [0, (y[1] - y[0]) * 4],
            ],
            base: 0,
            top: top * 4,
            roof: Roof::Flat,
            clip: false,
        };
        let zone = |key: &str, x0: i32, x1: i32| Zone {
            key: key.into(),
            outline: vec![[x0, 0], [x1, 0], [x1, 8192], [x0, 8192]],
            air: Vec::new(),
        };
        let spawn = |x: i32, y: i32, rest: &str| {
            format!(
                "{{\n\"classname\" \"gm_spawn\"\n\"rest\" \"{rest}\"\n\"origin\" \"{x} {y} 40\"\n\"angle\" \"90\"\n}}\n"
            )
        };
        let bar = "{\n\"classname\" \"gm_gate\"\n\"key\" \"narrows\"\n\"inside\" \"monastery_valley\"\n\"origin\" \"4096 6000 72\"\n\"size\" \"16 256 144\"\n}\n";
        Source {
            side: 4096,
            spacing: 64,
            tiles,
            solids: vec![
                slab([4096, 4600], [1900, 2100], 90),
                slab([5000, 5200], [1900, 2100], 40),
            ],
            zones: vec![
                zone("monastery_valley", 0, 4096),
                zone("lake_country", 4096, 8192),
            ],
            waters: vec![
                water("ford", 20, [1000, 1400], [1000, 3000]),
                water("sea", 100, [4096, 8192], [0, 8192]),
            ],
            places: [
                spawn(2000, 2000, "r1"),
                spawn(3000, 6000, "r2"),
                if gate { bar.to_string() } else { String::new() },
            ]
            .concat(),
            ..Source::default()
        }
        .write(&dir)
        .unwrap();
        let (world, _) = ZoneWorld::load_land(&dir).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        world
    }

    /// A body's origin standing on ground of the height `ground` at `(x, y)`.
    fn on(x: f32, y: f32, ground: f32) -> Vec3 {
        Vec3::new(x, y, ground + 24.0)
    }

    /// The body moved to `at`, standing there (on ground or not), as its frames would leave
    /// it.
    fn stand(run: &mut Run, id: EntityId, at: Vec3, on_ground: bool) {
        let p = run.zone.player_mut(id).unwrap();
        p.mover.mv.origin = at;
        p.mover.mv.on_ground = on_ground;
    }

    fn at(run: &Run, id: EntityId) -> Vec3 {
        run.zone.player(id).unwrap().mover.mv.origin
    }

    /// The looks of `secs` seconds from the tick `from` on, at the zone's own pace, every
    /// body running a frame a tick between them as its client's frames would have it; the
    /// tick after the last.
    fn looks(run: &mut Run, from: u64, secs: f32) -> u64 {
        looks_framed(run, from, secs, true)
    }

    /// [`looks`], the bodies running frames between the looks or (`frames` false) none, as
    /// with a client that has sent nothing yet.
    fn looks_framed(run: &mut Run, from: u64, secs: f32, frames: bool) -> u64 {
        let every = (run.rate.hz() as u64 / LOOKS_A_SECOND).max(1);
        let n = (secs * LOOKS_A_SECOND as f32).round() as u64;
        for k in 0..n {
            run.look_at_water(from + k * every);
            let ids: Vec<EntityId> = run.zone.players().map(|p| p.id).collect();
            for id in ids.into_iter().filter(|_| frames) {
                run.zone.player_mut(id).unwrap().executed_frames += every;
            }
        }
        from + n * every
    }

    /// The card's first case: a body walked into the sea is carried back to where it last
    /// stood dry, facing as it faced, with no velocity, after a second and not before.
    #[tokio::test]
    async fn a_body_walked_into_the_sea_is_carried_back_to_the_strand() {
        let mut run = a_run(a_shore("sea", false));
        let strand = on(4000.0, 3000.0, 0.0);
        let id = a_body(&mut run, strand);
        stand(&mut run, id, strand, true);
        let t = looks(&mut run, 0, 0.5);
        assert_eq!(run.wading.bodies[&id].dry, Some(strand));
        // Into the sea, on its bed, 100 under the level.
        let deep = on(4500.0, 3000.0, 0.0);
        stand(&mut run, id, deep, true);
        {
            let p = run.zone.player_mut(id).unwrap();
            p.mover.yaw = 1.25;
            p.mover.mv.velocity = Vec3::new(300.0, 0.0, 0.0);
        }
        // A short wade: not yet at three quarters of a second.
        let t = looks(&mut run, t, 0.75);
        assert_eq!(at(&run, id), deep);
        assert_eq!(run.wading.saved(id), Some(strand), "saved dry while deep");
        // Deep for the second: set down on the strand.
        looks(&mut run, t, 0.5);
        let p = run.zone.player(id).unwrap();
        assert_eq!(p.mover.mv.origin, strand);
        assert_eq!(p.mover.yaw, 1.25);
        assert_eq!(p.mover.mv.velocity, Vec3::ZERO);
        assert_eq!(run.wading.saved(id), None);
    }

    /// What is not carried back: a body on the jetty (its top within the waist of the
    /// level), one wading the ford, one over the water in the air; and what is, though it
    /// stands on something: a body on the slab sunk deeper than the waist.
    #[tokio::test]
    async fn a_deck_a_ford_and_the_air_are_not_deep_and_a_sunk_slab_is() {
        let mut run = a_run(a_shore("deck", false));
        let jetty = on(4400.0, 2000.0, 90.0);
        let ford = on(1200.0, 2000.0, 0.0);
        let air = on(4500.0, 4000.0, 100.0 - WAIST);
        let slab = on(5100.0, 2000.0, 40.0);
        let (a, b, c, d) = (
            a_body(&mut run, jetty),
            a_body(&mut run, ford),
            a_body(&mut run, air),
            a_body(&mut run, slab),
        );
        stand(&mut run, a, jetty, true);
        stand(&mut run, b, ford, true);
        stand(&mut run, c, air, false);
        stand(&mut run, d, slab, true);
        looks(&mut run, 0, 3.0);
        assert_eq!(at(&run, a), jetty);
        assert_eq!(at(&run, b), ford);
        assert_eq!(at(&run, c), air);
        // The jetty and the ford are dry places; the air is none.
        assert_eq!(run.wading.bodies[&a].dry, Some(jetty));
        assert_eq!(run.wading.bodies[&b].dry, Some(ford));
        assert_eq!(run.wading.bodies[&c].dry, None);
        // The slab's body had no dry place: the rest place nearest to it.
        let to = at(&run, d);
        assert!(
            to.truncate().distance(glam::Vec2::new(2000.0, 2000.0)) < 1.0,
            "{to}"
        );
    }

    /// A fall from a height into the deep (the Sea Cliffs' edge): carried back to where it
    /// last stood, not to where it left the ground's plane.
    #[tokio::test]
    async fn a_body_that_falls_into_the_deep_is_carried_back_to_where_it_last_stood() {
        let mut run = a_run(a_shore("fall", false));
        let edge = on(4090.0, 5000.0, 0.0);
        let id = a_body(&mut run, edge);
        stand(&mut run, id, edge, true);
        let t = looks(&mut run, 0, 0.25);
        // In the air over the sea: no dry place is taken, and it is not deep yet.
        stand(&mut run, id, on(4300.0, 5000.0, 400.0), false);
        let t = looks(&mut run, t, 2.0);
        assert_eq!(at(&run, id), on(4300.0, 5000.0, 400.0));
        // On the bed.
        stand(&mut run, id, on(4400.0, 5000.0, 0.0), true);
        looks(&mut run, t, 1.25);
        assert_eq!(at(&run, id), edge);
    }

    /// Knocked into the deep in a fight, with its pursuer after it: each is carried back to
    /// its own dry place. Another body standing on a dry place: the nearest free spot round
    /// it that is not deep.
    #[tokio::test]
    async fn each_body_has_its_own_dry_place_and_a_taken_one_gives_a_spot_beside_it() {
        let mut run = a_run(a_shore("fight", false));
        let (dry_a, dry_b) = (on(4000.0, 3000.0, 0.0), on(3900.0, 3400.0, 0.0));
        let (a, b) = (a_body(&mut run, dry_a), a_body(&mut run, dry_b));
        stand(&mut run, a, dry_a, true);
        stand(&mut run, b, dry_b, true);
        let t = looks(&mut run, 0, 0.25);
        stand(&mut run, a, on(4600.0, 3000.0, 0.0), true);
        stand(&mut run, b, on(4500.0, 3050.0, 0.0), true);
        let t = looks(&mut run, t, 1.25);
        assert_eq!(at(&run, a), dry_a);
        assert_eq!(at(&run, b), dry_b);
        // `b` walks onto `a`'s dry place... and `a`, back in the deep, is set down beside.
        let t = looks(&mut run, t, 0.25);
        stand(&mut run, a, on(4600.0, 3000.0, 0.0), true);
        stand(&mut run, b, dry_a, true);
        looks(&mut run, t, 1.25);
        let to = at(&run, a);
        assert_ne!(to, dry_a);
        assert!(to.distance(dry_a) <= 160.0 + 1.0, "{to}");
        assert!(
            to.x < 4096.0,
            "beside it on the strand, not in the sea: {to}"
        );
        assert_eq!(at(&run, b), dry_a);
    }

    /// One that dies in the deep is not carried: it lies where it fell (and gets up at the
    /// rest place nearest, the land's rule, `rest.rs`); a ghost and a body a scene holds are
    /// not looked at.
    #[tokio::test]
    async fn the_dead_a_ghost_and_a_held_body_are_not_carried() {
        let mut run = a_run(a_shore("dead", false));
        let strand = on(4000.0, 3000.0, 0.0);
        let deep = on(4500.0, 3000.0, 0.0);
        let ids: Vec<EntityId> = (0..3).map(|_| a_body(&mut run, strand)).collect();
        for (k, id) in ids.iter().enumerate() {
            let apart = Vec3::Y * 200.0 * k as f32;
            stand(&mut run, *id, strand + apart, true);
        }
        let t = looks(&mut run, 0, 0.25);
        for (k, id) in ids.iter().enumerate() {
            stand(&mut run, *id, deep + Vec3::Y * 200.0 * k as f32, true);
        }
        kill(&mut run, ids[0]);
        run.zone.set_ghost(ids[1], true);
        run.zone.player_mut(ids[2]).unwrap().staged = Some(0);
        let t = looks(&mut run, t, 3.0);
        for (k, id) in ids.iter().enumerate() {
            assert_eq!(at(&run, *id), deep + Vec3::Y * 200.0 * k as f32, "{k}");
        }
        // The ghost whose way did not open plays on: its second starts then.
        run.zone.set_ghost(ids[1], false);
        let t = looks(&mut run, t, 0.75);
        assert_eq!(at(&run, ids[1]), deep + Vec3::Y * 200.0);
        looks(&mut run, t, 0.5);
        assert_eq!(at(&run, ids[1]), strand + Vec3::Y * 200.0);
    }

    /// The gates' net and the water do not throw a body back and forth: an unbound body
    /// beyond the gate takes no dry place there, so the deep sets it down at a rest place,
    /// and the net (`keep_inside`) leaves it inside; a bound one's strand beyond the gate is
    /// its dry place.
    #[tokio::test]
    async fn a_dry_place_is_never_beyond_a_gate_shut_to_the_body() {
        let mut run = a_run(a_shore("gate", true));
        // The far zone's strip of dry ground: the jetty's top, beyond the gate's line.
        let beyond = on(4400.0, 2000.0, 90.0);
        let id = a_body(&mut run, beyond);
        let (mut yard, in_yard) = crate::zone::practice::tests::a_yard(
            false,
            "soldier",
            gm_core::vocab::Mode::Action,
            "starter_sword",
        );
        run.hub_slots
            .insert(id, yard.hub_slots.remove(&in_yard).unwrap());
        run.hub_slots.get_mut(&id).unwrap().journey = Default::default();
        stand(&mut run, id, beyond, true);
        let t = looks(&mut run, 0, 0.5);
        assert_eq!(run.wading.bodies[&id].dry, None, "unbound: kept out of it");
        stand(&mut run, id, on(4500.0, 3000.0, 0.0), true);
        let t = looks(&mut run, t, 1.25);
        let inside = at(&run, id);
        assert!(inside.x < 4096.0, "{inside}");
        run.keep_inside();
        assert_eq!(at(&run, id), inside);
        // Bound: the Narrows are open to it, and the jetty is its dry place.
        run.hub_slots.get_mut(&id).unwrap().journey = gm_net::control::Journey {
            passed: vec!["rite".into()],
            bound: true,
        };
        stand(&mut run, id, beyond, true);
        let t = looks(&mut run, t, 0.25);
        stand(&mut run, id, on(4500.0, 3000.0, 0.0), true);
        looks(&mut run, t, 1.25);
        assert_eq!(at(&run, id), beyond);
    }

    /// A character that leaves the game in the deep is saved at its dry place, facing as it
    /// faces; out of the deep, where it stands.
    #[tokio::test]
    async fn who_leaves_in_the_deep_is_saved_on_the_strand() {
        let mut run = a_run(a_shore("saved", false));
        let strand = on(4000.0, 3000.0, 0.0);
        let deep = on(4500.0, 3000.0, 0.0);
        let id = a_body(&mut run, strand);
        stand(&mut run, id, strand, true);
        let t = looks(&mut run, 0, 0.25);
        stand(&mut run, id, deep, true);
        run.zone.player_mut(id).unwrap().mover.yaw = 2.0;
        let t = looks(&mut run, t, 0.5);
        let p = run.zone.player(id).unwrap();
        let saved = crate::zone::rest::saved_place(p, &run.fell_rest, &run.wading);
        assert_eq!(saved, (strand, 2.0));
        stand(&mut run, id, on(3000.0, 3000.0, 0.0), true);
        looks(&mut run, t, 0.25);
        let p = run.zone.player(id).unwrap();
        let saved = crate::zone::rest::saved_place(p, &run.fell_rest, &run.wading);
        assert_eq!(saved, (on(3000.0, 3000.0, 0.0), 2.0));
    }

    // ---------- held on no floor ----------

    /// Review RV15's fold: a body at rest on no floor is set down where it last stood, with
    /// no velocity, after three seconds and not before; while it is held it is saved there.
    #[tokio::test]
    async fn a_body_at_rest_on_no_floor_is_set_down_where_it_last_stood() {
        let mut run = a_run(a_shore("held", false));
        let floor = on(3000.0, 3000.0, 0.0);
        let id = a_body(&mut run, floor);
        stand(&mut run, id, floor, true);
        let t = looks(&mut run, 0, 0.5);
        // Wedged: in the air, where every look finds it again, its speed grown under gravity.
        let wedged = on(3100.0, 3000.0, 40.0);
        stand(&mut run, id, wedged, false);
        run.zone.player_mut(id).unwrap().mover.mv.velocity = Vec3::new(0.0, 0.0, -2000.0);
        let t = looks(&mut run, t, 3.0);
        assert_eq!(at(&run, id), wedged);
        assert_eq!(run.wading.saved(id), Some(floor), "saved where it stood");
        looks(&mut run, t, 0.5);
        let p = run.zone.player(id).unwrap();
        assert_eq!(p.mover.mv.origin, floor);
        assert_eq!(p.mover.mv.velocity, Vec3::ZERO);
        assert_eq!(run.wading.saved(id), None);
    }

    /// TB-240: a body whose client has sent no frame yet rests where the zone put it, over
    /// the ground and not on it (it runs no step until a frame comes). It is not held, however
    /// long its client takes; once its frames run and it still rests on no floor, it is set
    /// down after three seconds of them, as any body is.
    #[tokio::test]
    async fn a_body_that_runs_no_frame_is_not_held_however_long_it_rests() {
        let mut run = a_run(a_shore("quiet", false));
        let put = on(3000.0, 3000.0, 16.0);
        let id = a_body(&mut run, put);
        assert!(!run.zone.player(id).unwrap().mover.mv.on_ground);
        let t = looks_framed(&mut run, 0, 10.0, false);
        assert_eq!(at(&run, id), put, "set down before its first frame");
        assert_eq!(run.wading.saved(id), None);
        // Its frames come and it still rests on no floor: three seconds of them and a look.
        let t = looks(&mut run, t, 3.0);
        assert_eq!(at(&run, id), put);
        looks(&mut run, t, 0.5);
        assert_ne!(at(&run, id), put, "held three seconds of its own frames");
    }

    /// What is on no floor and not at rest is left alone: a long fall, and the slowest slide
    /// down a face (12 units a second, 3 between two looks).
    #[tokio::test]
    async fn a_fall_and_a_slow_slide_are_not_at_rest() {
        let mut run = a_run(a_shore("slide", false));
        let top = on(3000.0, 3000.0, 4000.0);
        let beside = top + Vec3::X * 200.0;
        let (a, b) = (a_body(&mut run, top), a_body(&mut run, beside));
        let every = (run.rate.hz() as u64 / LOOKS_A_SECOND).max(1);
        for k in 0..40u64 {
            stand(&mut run, a, top - Vec3::Z * 90.0 * k as f32, false);
            stand(&mut run, b, beside - Vec3::Z * 3.0 * k as f32, false);
            run.look_at_water(k * every);
        }
        assert_eq!(at(&run, a), top - Vec3::Z * 90.0 * 39.0);
        assert_eq!(at(&run, b), beside - Vec3::Z * 3.0 * 39.0);
    }

    /// A land of 8,192 units a side, level at 576 but for a pit at (2048, 2048): four faces
    /// that fall 3 in 2 (56 degrees: no floor) to a point, 384 units from its rim each way
    /// (review RV15's pit). One zone, the rest place `r1` at (3000, 3000).
    fn a_pit(name: &str) -> ZoneWorld {
        let dir = std::env::temp_dir().join(format!("gm-water-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        // The ground's height in quarter units.
        let q = |x: i64, y: i64| (6 * (x - 2048).abs().max((y - 2048).abs())).min(4 * 576) as i32;
        let tiles = [[0, 0], [1, 0], [0, 1], [1, 1]]
            .map(|at| {
                (
                    Tile::from_fn(at, 4096, 128, q).unwrap(),
                    TileData::default(),
                )
            })
            .to_vec();
        Source {
            side: 4096,
            spacing: 128,
            tiles,
            zones: vec![Zone {
                key: "monastery_valley".into(),
                outline: vec![[0, 0], [8192, 0], [8192, 8192], [0, 8192]],
                air: Vec::new(),
            }],
            places: "{\n\"classname\" \"gm_spawn\"\n\"rest\" \"r1\"\n\"origin\" \"3000 3000 616\"\n\"angle\" \"90\"\n}\n".into(),
            ..Source::default()
        }
        .write(&dir)
        .unwrap();
        let (world, _) = ZoneWorld::load_land(&dir).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        world
    }

    /// The rule by the mover's own steps (review RV15, finding 1): a body that walks off
    /// level ground into a pit of faces steeper than a floor slides to its point and rests
    /// there on no floor, with no way out of its own; the zone sets it down on the ground it
    /// left, where it stands.
    #[tokio::test]
    async fn a_body_in_a_pit_of_faces_is_set_down_on_the_ground_it_left() {
        let mut run = a_run(a_pit("pit"));
        let id = a_walker(&mut run, on(1400.0, 2048.0, 577.0));
        // East over the rim (x 1664), two seconds; then it holds nothing.
        let (t, walked) = walk(&mut run, id, 0, 2, |_| Some(0.0));
        assert!(walked.set_down.is_empty(), "{walked:?}");
        let (t, slid) = walk(&mut run, id, t, 2, |_| None);
        let low = at(&run, id);
        assert!(slid.set_down.is_empty(), "{slid:?}");
        assert!(low.z < 576.0 - 200.0, "down in the pit: {low}");
        assert!(!run.zone.player(id).unwrap().mover.mv.on_ground);
        // Six seconds more with nothing held: set down once, and it stays where it is put.
        let (_, held) = walk(&mut run, id, t, 6, |_| None);
        assert_eq!(held.set_down.len(), 1, "{held:?}");
        let to = held.set_down[0];
        assert!(
            to.x < 1664.0 && (to.z - 600.0).abs() < 1.0,
            "on the level it left: {to}"
        );
        let p = run.zone.player(id).unwrap();
        assert!(p.mover.mv.on_ground && p.mover.mv.origin.distance(to) < 1.0);
    }

    // ---------- walked by the mover ----------

    /// What a walk came to: how often the body was carried back and where it was set down
    /// each time; the most ticks it was deep in one stretch; the farthest it came, on the
    /// ground's plane, from where a stretch in the deep began; whether it was ever deep.
    #[derive(Debug, Default)]
    struct Walked {
        set_down: Vec<Vec3>,
        deep_ticks: u64,
        far: f32,
        was_deep: bool,
    }

    /// A body of a preset at `at`, driven a frame a tick by the test as a mind drives its
    /// own: the mover's real walk on the real ground.
    fn a_walker(run: &mut Run, at: Vec3) -> EntityId {
        let id = a_body(run, at);
        run.zone.player_mut(id).unwrap().driver = gm_core::sim::Driver::Mind;
        id
    }

    fn is_deep(run: &Run, o: Vec3) -> bool {
        let land = run.world.land().unwrap();
        let feet = o.z + Hull::Player.mins().z;
        deep_at(land.waters(), &run.wading.bounds, o.x, o.y, feet)
    }

    /// `secs` of the zone's ticks from the tick `from`: each tick the body's frame (forward
    /// held, facing `yaw(where it stands)`), the simulation's step, and the water's look at
    /// its own pace. The tick after the last, and what the walk came to.
    fn walk(
        run: &mut Run,
        id: EntityId,
        from: u64,
        secs: u64,
        yaw: impl Fn(Vec3) -> Option<f32>,
    ) -> (u64, Walked) {
        let every = (run.rate.hz() as u64 / LOOKS_A_SECOND).max(1);
        let mut out = Walked::default();
        let (mut stretch, mut began) = (0u64, Vec3::ZERO);
        for t in from..from + secs * run.rate.hz() as u64 {
            let here = at(run, id);
            let input = match yaw(here) {
                Some(yaw) => gm_core::sim::Input {
                    yaw,
                    forward: 1.0,
                    ..Default::default()
                },
                None => gm_core::sim::Input {
                    yaw: run.zone.player(id).unwrap().mover.yaw,
                    ..Default::default()
                },
            };
            run.zone.drive(id, input);
            run.zone
                .step(&crate::zone::fixtures::walled(&run.world, &run.fixed));
            run.zone.events.clear();
            let before = at(run, id);
            if is_deep(run, before) {
                if stretch == 0 {
                    began = before;
                }
                stretch += 1;
                out.was_deep = true;
                out.deep_ticks = out.deep_ticks.max(stretch);
                out.far = out.far.max(before.truncate().distance(began.truncate()));
            } else {
                stretch = 0;
            }
            if t.is_multiple_of(every) {
                run.look_at_water(t);
                let after = at(run, id);
                if after != before {
                    out.set_down.push(after);
                    stretch = 0;
                }
            }
        }
        (from + secs * run.rate.hz() as u64, out)
    }

    /// The longest a body is deep in one stretch: the wade and the looks about it.
    fn wade_ticks(run: &Run) -> u64 {
        let every = (run.rate.hz() as u64 / LOOKS_A_SECOND).max(1);
        u64::from(run.rate.ms_to_ticks(WADE_MS)) + 2 * every
    }

    /// The rule by the mover's own walk: a body that holds forward into the sea is carried
    /// back to the strand again and again, is never deep for longer than the wade, and gets
    /// no farther into the sea than it runs in that time.
    #[tokio::test]
    async fn a_body_that_keeps_walking_into_the_sea_keeps_coming_back() {
        let mut run = a_run(a_shore("walk", false));
        let id = a_walker(&mut run, on(3800.0, 5000.0, 1.0));
        let (_, w) = walk(&mut run, id, 0, 12, |_| Some(0.0));
        assert!(w.set_down.len() >= 3, "{w:?}");
        assert!(w.deep_ticks <= wade_ticks(&run), "{w:?}");
        assert!(w.far <= 640.0, "{w:?}");
        for to in &w.set_down {
            assert!(to.x < 4096.0 && !is_deep(&run, *to), "{to}");
        }
    }

    // ---------- on the built country (`GM_TEST_LAND`) ----------

    fn the_country() -> Run {
        let dir = std::env::var("GM_TEST_LAND").expect("GM_TEST_LAND: a built country");
        let (world, _) = ZoneWorld::load_land(std::path::Path::new(&dir)).unwrap();
        a_run(world)
    }

    /// Where a body set down from high over `(x, y)` comes to stand: on the ground or on
    /// what stands there. `None` where it would start in a solid or nothing is under it.
    fn stood(run: &Run, x: f32, y: f32) -> Option<Vec3> {
        let land = run.world.land().unwrap();
        let top = land.ground_at(x, y)?.height + 2048.0;
        let walled = crate::zone::fixtures::walled(&run.world, &run.fixed);
        let from = Vec3::new(x, y, top);
        let down = gm_core::trace::CollisionWorld::trace(
            &walled,
            Hull::Player,
            from,
            from - Vec3::Z * 4096.0,
        );
        (!down.start_solid && down.fraction < 1.0).then_some(down.end)
    }

    /// From `from`, along each of 64 ways, how far off the ground first lies deep (a step of
    /// 32 units, to `reach`): the ways that find deep ground, the nearest first.
    fn ways_to_the_deep(run: &Run, from: glam::Vec2, reach: f32) -> Vec<(f32, f32)> {
        let land = run.world.land().unwrap();
        let mut ways = Vec::new();
        for k in 0..64 {
            let yaw = k as f32 * 360.0 / 64.0;
            let dir = glam::Vec2::from_angle(yaw.to_radians());
            let mut d = 0.0;
            while d <= reach {
                let p = from + dir * d;
                let deep = land.ground_at(p.x, p.y).is_some_and(|g| {
                    deep_at(land.waters(), &run.wading.bounds, p.x, p.y, g.height)
                });
                if deep {
                    ways.push((d, yaw));
                    break;
                }
                d += 32.0;
            }
        }
        ways.sort_by(|a, b| a.0.total_cmp(&b.0));
        ways
    }

    /// A body walked from 20 m short of the deep nearest to `from` straight into it, forward
    /// held for 20 s: the first of the six nearest ways on which it comes to be deep.
    fn walked_into_the_deep(run: &mut Run, from: glam::Vec2, reach: f32) -> Option<Walked> {
        for (far, yaw) in ways_to_the_deep(run, from, reach).into_iter().take(6) {
            let dir = glam::Vec2::from_angle(yaw.to_radians());
            let start = from + dir * (far - 640.0).max(0.0);
            let Some(start) = stood(run, start.x, start.y) else {
                continue;
            };
            let id = a_walker(run, start);
            let (_, w) = walk(run, id, 0, 20, |_| Some(yaw));
            run.zone.remove_player(id);
            if w.was_deep {
                println!(
                    "from {from}: deep {far:.0} u off at yaw {yaw:.0}: set down {} times (first at {:?}), deep at most {} ticks, {:.0} u into it",
                    w.set_down.len(),
                    w.set_down.first(),
                    w.deep_ticks,
                    w.far
                );
                return Some(w);
            }
        }
        None
    }

    fn rest(run: &Run, key: &str) -> glam::Vec2 {
        let place = run.world.rest_places.iter().find(|r| r.key == key);
        place
            .unwrap_or_else(|| panic!("no rest place {key}"))
            .middle
    }

    fn water_middle(run: &Run, key: &str) -> glam::Vec2 {
        let land = run.world.land().unwrap();
        let k = land.waters().iter().position(|w| w.key == key).unwrap();
        let b = run.wading.bounds[k];
        glam::Vec2::new((b[0] + b[2]) as f32 * 0.5, (b[1] + b[3]) as f32 * 0.5)
    }

    /// docs/WORLD.md 2.3 on the country: from the three sea zones' rest places, the Ferry
    /// House's and beside two deep reaches of the river, a body that walks into the nearest
    /// deep water is carried back every time, is never deep for longer than the wade, comes
    /// no farther into it than it runs in that time, and is always set down where it is not
    /// deep. (The Sea Cliffs' way is a fall from the edge into the sea.)
    #[tokio::test]
    #[ignore = "needs a built country in GM_TEST_LAND"]
    async fn on_the_country_the_sea_the_lake_and_the_river_carry_a_body_back() {
        let mut run = the_country();
        let mut from: Vec<(String, glam::Vec2)> = [
            "river_mouth.1",
            "sea_cliffs.1",
            "salt_marsh.1",
            "lake_country.1",
        ]
        .iter()
        .map(|k| (k.to_string(), rest(&run, k)))
        .collect();
        for k in ["river.01", "river.10"] {
            from.push((
                k.to_string(),
                water_middle(&run, k) + glam::Vec2::new(0.0, 1500.0),
            ));
        }
        for (name, from) in from {
            let w = walked_into_the_deep(&mut run, from, 160_000.0)
                .unwrap_or_else(|| panic!("{name}: no way into the deep was walked"));
            assert!(!w.set_down.is_empty(), "{name}: {w:?}");
            assert!(w.deep_ticks <= wade_ticks(&run), "{name}: {w:?}");
            assert!(w.far <= 640.0, "{name}: {w:?}");
            for to in &w.set_down {
                assert!(!is_deep(&run, *to), "{name}: set down in the deep at {to}");
            }
        }
    }

    /// What the country's water does not carry back: a body that walks the Great Bridge
    /// over the river from end to end; one that stands in the edge of the mill pond, of the
    /// fishpond, of a reach of the valley's stream and of the City's river, wet to the waist
    /// at most; one on the Sea Bridge's deck and on the Old Causeway's goal.
    #[tokio::test]
    #[ignore = "needs a built country in GM_TEST_LAND"]
    async fn on_the_country_a_bridge_a_ford_and_a_pond_s_edge_carry_nobody_back() {
        let mut run = the_country();
        let land = run.world.land().unwrap();
        let area = |key: &str| {
            let e = land
                .places()
                .iter()
                .find(|e| e.get("classname") == Some("gm_area") && e.get("key") == Some(key));
            let e = e.unwrap_or_else(|| panic!("no area {key}"));
            let v = |k: &str| -> Vec<f32> {
                let text = e.get(k).unwrap();
                text.split(' ').map(|n| n.parse().unwrap()).collect()
            };
            (v("origin"), v("size"))
        };
        // The Great Bridge, along its length: from its north end to its south end.
        let (o, s) = area("south_bridge");
        let (north, south) = (o[1] + s[1] * 0.5 - 64.0, o[1] - s[1] * 0.5 + 64.0);
        let start = stood(&run, o[0], north).expect("the bridge's north end");
        let wet_under = land.water_at(o[0], o[1]).is_some();
        let id = a_walker(&mut run, start);
        let (_, w) = walk(&mut run, id, 0, 30, |here| {
            (here.y > south).then_some(270.0)
        });
        let end = at(&run, id);
        println!(
            "the Great Bridge: from {start} to {end}, water under its middle {wet_under}: {w:?}"
        );
        assert!(wet_under && end.y <= south + 1.0, "{end}");
        assert!(w.set_down.is_empty() && !w.was_deep, "{w:?}");
        run.zone.remove_player(id);
        // The edges: the deepest ground of each water a body still wades, found on a grid of
        // 16 units over its bounds; of the stream's reaches the first three that have one.
        let land = run.world.land().unwrap();
        let wading_in = |k: usize| {
            let (w, b) = (&land.waters()[k], run.wading.bounds[k]);
            let mut best: Option<(f32, Vec3)> = None;
            for i in 0..=(b[2] - b[0]) / 16 {
                for j in 0..=(b[3] - b[1]) / 16 {
                    let (x, y) = ((b[0] + i * 16) as f32, (b[1] + j * 16) as f32);
                    if w.holds(x, y)
                        && let Some(o) = stood(&run, x, y)
                    {
                        let depth = w.level_units() - (o.z + Hull::Player.mins().z);
                        if depth > 4.0 && depth <= WAIST && best.is_none_or(|(d, _)| depth > d) {
                            best = Some((depth, o));
                        }
                    }
                }
            }
            best.map(|(depth, o)| (w.key.clone(), depth, o))
        };
        let named = |key: &str| land.waters().iter().position(|w| w.key == key).unwrap();
        let mut edges: Vec<(String, f32, Vec3)> = ["pond", "fishpond", "river.05"]
            .iter()
            .map(|key| wading_in(named(key)).unwrap_or_else(|| panic!("{key}: no wading ground")))
            .collect();
        let streams =
            (0..land.waters().len()).filter(|k| land.waters()[*k].key.starts_with("stream"));
        edges.extend(streams.filter_map(wading_in).take(3));
        assert_eq!(edges.len(), 6, "{edges:?}");
        let mut stand_at = Vec::new();
        for (key, depth, o) in edges {
            println!("{key}: wading {depth:.1} u deep at {o}");
            stand_at.push((key, o));
        }
        // The Sea Bridge's deck at its goal, and the Old Causeway's goal.
        for key in ["sea_bridge", "old_causeway"] {
            let e = land
                .places()
                .iter()
                .find(|e| e.get("classname") == Some("gm_goal") && e.get("key") == Some(key));
            let o: Vec<f32> = e
                .unwrap()
                .get("origin")
                .unwrap()
                .split(' ')
                .map(|n| n.parse().unwrap())
                .collect();
            let o = stood(&run, o[0], o[1]).unwrap_or_else(|| panic!("{key}: nowhere to stand"));
            println!("{key}: stands at {o}");
            stand_at.push((key.to_string(), o));
        }
        for (key, o) in stand_at {
            let id = a_walker(&mut run, o);
            let (_, w) = walk(&mut run, id, 0, 4, |_| None);
            let end = at(&run, id);
            assert!(w.set_down.is_empty() && !w.was_deep, "{key}: {w:?}");
            assert!(end.distance(o) <= 8.0, "{key}: {o} to {end}");
            assert_eq!(run.wading.bodies[&id].dry, Some(end), "{key}");
            run.zone.remove_player(id);
        }
    }

    /// The world's walk (`assets/land/six/walk-loop.csv`, the walk gate's loop through the
    /// nine zones) never leads through deep water: at every 16 units of it a body let down
    /// from above stands on ground or a deck that is not deep, so the water rule sets no
    /// walker of the gate down.
    #[tokio::test]
    #[ignore = "needs a built country in GM_TEST_LAND"]
    async fn on_the_country_the_world_s_walk_never_stands_in_the_deep() {
        let run = the_country();
        let table = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets/land/six/walk-loop.csv");
        let text = std::fs::read_to_string(table).unwrap();
        let points: Vec<glam::Vec2> = text
            .lines()
            .skip(1)
            .map(|row| {
                let mut cells = row.split(',').skip(1).map(|c| c.parse::<f32>().unwrap());
                glam::Vec2::new(cells.next().unwrap(), cells.next().unwrap())
            })
            .collect();
        assert!(points.len() > 3000, "{}", points.len());
        let land = run.world.land().unwrap();
        let (mut looked, mut wet, mut deep) = (0, 0, Vec::new());
        for pair in points.windows(2) {
            let steps = (pair[0].distance(pair[1]) / 16.0).ceil().max(1.0) as usize;
            for k in 0..steps {
                let p = pair[0].lerp(pair[1], k as f32 / steps as f32);
                let Some(o) = stood(&run, p.x, p.y) else {
                    continue;
                };
                looked += 1;
                let feet = o.z + Hull::Player.mins().z;
                wet += usize::from(land.water_at(p.x, p.y).is_some_and(|w| w.level > feet));
                if is_deep(&run, o) {
                    deep.push(o);
                }
            }
        }
        println!(
            "the walk: {looked} places looked at, {wet} wet, {} deep",
            deep.len()
        );
        assert!(looked > 80_000, "{looked}");
        assert!(
            deep.is_empty(),
            "{} deep, the first {:?}",
            deep.len(),
            deep.first()
        );
    }
}
