//! Where a body stands on land (docs/WORLD.md 5): a body that fell gets up at the rest place
//! nearest to where it fell, out of a fight's reach when another is as near; a character that
//! left the game on the land arrives where it stood when a body can stand there, beside it when
//! only a body is in the way, else at the rest place nearest to that; one that left while down
//! was saved where it would have got up. On a map nothing here is asked: its bodies get up at a
//! free spawn of their team (gm-core's respawn) and arrive where the map says, as before.

use std::collections::HashMap;

use glam::{Vec2, Vec3};
use gm_core::collide::Aabb;
use gm_core::movement::PlayerState;
use gm_core::sim::{Player, Spawn, Zone};
use gm_core::trace::{CollisionWorld, Contents, Hull};
use gm_core::vocab::EntityId;
use tracing::info;

use super::Run;
use crate::world::RestPlace;

/// How far a fight reaches from a body in it, on the ground's plane: a little beyond the
/// longest reach of the content's abilities (1,500 units, the farthest bolt) and a
/// companion's sight (1,400). A body standing up farther than this from everybody who
/// fights is out of every blow, bolt and area of those fights at that moment.
pub const FIGHT_REACH: f32 = 1536.0;

/// A rest place no more than this farther than the nearest is as near: five seconds' walk at
/// a body's run (306 units a second). A share of the distance would forbid the step aside
/// where it matters most, a body killed beside a rest place by somebody standing on it.
pub const AS_NEAR: f32 = 1536.0;

/// How far under a body the ground may be for it to stand (gm-core's `spot_near` asks the
/// same).
const GROUND_BELOW: f32 = 96.0;

/// The rest place for a body that fell at `fell`: the nearest by the distance on the ground's
/// plane (ties: the first in the places' order), unless a fight reaches it (one of `fighters`
/// stands within [`FIGHT_REACH`] of its middle) and another that no fight reaches is as near
/// (within [`AS_NEAR`] of the nearest's distance): then the nearest of those. `None` when the
/// land has no rest place.
pub fn rest_place_for<'a>(
    places: &'a [RestPlace],
    fell: Vec3,
    fighters: &[Vec2],
) -> Option<&'a RestPlace> {
    let at = fell.truncate();
    let dist = |r: &RestPlace| r.middle.distance(at);
    // (`min_by` gives the first of equals.)
    let nearest = places.iter().min_by(|a, b| dist(a).total_cmp(&dist(b)))?;
    let fought = |r: &RestPlace| fighters.iter().any(|f| f.distance(r.middle) <= FIGHT_REACH);
    if !fought(nearest) {
        return Some(nearest);
    }
    let limit = dist(nearest) + AS_NEAR;
    places
        .iter()
        .filter(|r| dist(r) <= limit && !fought(r))
        .min_by(|a, b| dist(a).total_cmp(&dist(b)))
        .or(Some(nearest))
}

/// Whether a body could stand at `origin` if nobody were there: the hull is in open space and
/// ground is under it within 96 units.
pub fn open_ground(world: &dyn CollisionWorld, origin: Vec3) -> bool {
    let hull = Hull::Player;
    if !origin.is_finite() || world.point_contents(hull, origin) != Contents::Empty {
        return false;
    }
    let down = world.trace(hull, origin, origin - Vec3::Z * GROUND_BELOW);
    !down.start_solid && down.fraction < 1.0
}

/// Whether a body can stand at `origin`: [`open_ground`], and no living body is in the way.
pub fn stands_free(zone: &Zone, world: &dyn CollisionWorld, origin: Vec3) -> bool {
    if !open_ground(world, origin) {
        return false;
    }
    let bb = Aabb::around(origin, Hull::Player);
    !zone.players().any(|p| p.alive && p.aabb().overlaps(&bb))
}

/// Where a character is saved, and facing which way: where it stands; on land, while it is
/// down, the rest spot it gets up at (`fell_rest`, written when it fell; review RV2, F5);
/// while it is in deep water, its dry place (WORLD.md 2.3).
pub fn saved_place(
    p: &Player,
    fell_rest: &HashMap<EntityId, (Vec3, f32)>,
    wading: &super::water::Wading,
) -> (Vec3, f32) {
    match fell_rest.get(&p.id) {
        Some(&spot) if !p.alive => spot,
        _ if !p.alive => (p.mover.mv.origin, p.mover.yaw),
        _ => (wading.saved(p.id).unwrap_or(p.mover.mv.origin), p.mover.yaw),
    }
}

/// Where in a rest place a body stands, and which way it faces: the first of its spawns it
/// can stand on, facing as that spawn faces; when every one is taken, a free spot round them
/// ([`crate::world::free_spot`]), facing as the spawn it is found at faces.
pub fn spot_in(zone: &Zone, world: &dyn CollisionWorld, place: &RestPlace) -> (Vec3, f32) {
    if let Some(s) = place
        .spawns
        .iter()
        .find(|s| stands_free(zone, world, s.origin))
    {
        return (s.origin, s.yaw);
    }
    // All taken: the ground round them (review RW2, F3), and only then the first spawn.
    let first = place.spawns[0];
    crate::world::free_spot(zone, world, &place.spawns, 0).unwrap_or((first.origin, first.yaw))
}

/// How far from its nearest rest place a saved place that is no open ground and lies outside
/// every zone of the land may be and still count as a place (review RV8, finding 1; WORLD.md
/// 16): 512 m on the ground's plane. A body leaves where it stood; one that cannot stand there
/// again (the land rebuilt under it) is put at the rest place nearest to it. Inside a zone of
/// the land that holds however far the rest place is (review RV12, finding 2: the valley's
/// Lower Farm lies up to 631 m from every rest place, the Old Quarry up to 802 m, and each
/// outer zone has one); outside every zone only when it is within this reach, else the body
/// arrives where those with no place do.
pub(super) const SAVED_PLACE_REACH: f32 = 512.0 * 32.0;

impl Run {
    /// Where the bodies that fight stand (they dealt or took damage within the fight lock),
    /// on the ground's plane.
    fn fighters(&self) -> Vec<Vec2> {
        let lock = self
            .rate
            .ms_to_ticks(self.cfg.gear_after_fight.as_millis() as u32);
        let now = self.zone.tick;
        self.zone
            .players()
            .filter(|p| p.alive && p.fought_within(now, lock))
            .map(|p| p.mover.mv.origin.truncate())
            .collect()
    }

    /// On land: the spot, the facing and the key of the rest place nearest to `near` by
    /// [`rest_place_for`]; `None` on a map or a land without one.
    pub(super) fn rest_spot(&self, near: Vec3) -> Option<(Vec3, f32, String)> {
        self.world.land()?;
        let place = rest_place_for(&self.world.rest_places, near, &self.fighters())?;
        let walled = super::fixtures::walled(&self.world, &self.fixed);
        let (origin, yaw) = spot_in(&self.zone, &walled, place);
        Some((origin, yaw, place.key.clone()))
    }

    /// `ZoneEvent::Killed`, on land: where the body fell, for where it gets up, and the rest
    /// spot nearest to that as it is now, where the character is saved while it is down. A
    /// human's body only: a creature or a companion gets up where its mind puts it, and nothing
    /// was ever read of what was kept for one (review RV6, 9).
    pub(super) fn note_fall(&mut self, victim: EntityId) {
        if self.world.land().is_none() || self.director.kind_of(victim) != gm_ai::BodyKind::Human {
            return;
        }
        let Some(fell) = self.zone.player(victim).map(|p| p.mover.mv.origin) else {
            return;
        };
        self.fell_at.insert(victim, fell);
        if let Some((at, yaw, _)) = self.rest_spot(fell) {
            self.fell_rest.insert(victim, (at, yaw));
        }
    }

    /// On land, where a character that left at `saved` (where it stood, facing) arrives, and
    /// how (a key for the log): there, when a body can stand there; beside it, spread as
    /// arrivals are ([`crate::world::free_spot`] round it), when it is open ground and only a
    /// body is in the way (2026-12-26, review RV2, F6); else at the rest place nearest to it.
    /// `None` when none of these is to be had.
    /// (A saved place that is no open ground, outside every zone of the land, with no rest
    /// place within [`SAVED_PLACE_REACH`] on the ground's plane is no place: `None`, and the
    /// body arrives where those with no place do, WORLD.md 16. Inside a zone it is the
    /// nearest rest place, however far: review RV12, finding 2.)
    pub(super) fn land_return(&self, saved: (Vec3, f32)) -> Option<((Vec3, f32), &'static str)> {
        let (origin, yaw) = saved;
        let walled = super::fixtures::walled(&self.world, &self.fixed);
        if stands_free(&self.zone, &walled, origin) {
            return Some((saved, "left"));
        }
        if open_ground(&walled, origin) {
            let spot = [Spawn {
                origin,
                yaw,
                team: 0,
            }];
            if let Some(at) = crate::world::free_spot(&self.zone, &walled, &spot, 0) {
                return Some((at, "beside"));
            }
        }
        let in_zone = self
            .world
            .land()
            .is_some_and(|land| land.zone_at(origin.x, origin.y).is_some());
        self.rest_spot(origin)
            .filter(|(at, _, _)| in_zone || (*at - origin).truncate().length() <= SAVED_PLACE_REACH)
            .map(|(at, yaw, _)| ((at, yaw), "rest"))
    }

    /// `ZoneEvent::Respawned` of a body a client drives, on land: it stands at the rest place
    /// nearest to where it fell (WORLD.md 5), facing as the rest place's spawn faces, not
    /// where gm-core's respawn put it (a spawn of the land at random). The rest of the
    /// respawn (its pools, its pending build, what it carries) is gm-core's, and the move
    /// comes before anybody is sent a snapshot of the body up. On a map nothing changes.
    ///
    /// Only a body that fell is moved (it has an entry in `fell_at`, which every `Killed`
    /// writes): gm-core tells a living body's change of build (`Zone::set_build`) and a game
    /// master's respec (`Zone::respec_now`) as a `Respawned` too, and those stand where they
    /// are (review RV2, F1).
    pub(super) fn stand_at_rest(&mut self, id: EntityId) {
        if self.world.land().is_none() {
            return;
        }
        self.fell_rest.remove(&id);
        let Some(fell) = self.fell_at.remove(&id) else {
            return;
        };
        // The body is up already where the respawn put it: it is nobody's obstacle while
        // its place is chosen, its own least, and it fights nobody.
        let Some(p) = self.zone.player_mut(id) else {
            return;
        };
        p.alive = false;
        let spot = self.rest_spot(fell);
        let Some(p) = self.zone.player_mut(id) else {
            return;
        };
        p.alive = true;
        let Some((origin, yaw, key)) = spot else {
            return;
        };
        p.mover.mv = PlayerState::new(origin);
        p.mover.yaw = yaw;
        info!(
            entity = id,
            fell = format_args!("{:.0},{:.0},{:.0}", fell.x, fell.y, fell.z),
            at = format_args!("{:.0},{:.0},{:.0}", origin.x, origin.y, origin.z),
            yaw = format_args!("{yaw:.1}"),
            away = format_args!("{:.0}", (origin - fell).truncate().length()),
            rest = %key,
            "got up at a rest place"
        );
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::{ZoneConfig, ZoneWorld};
    use gm_core::sim::{HitKind, RESPAWN_MS, Spawn, ZoneEvent};
    use gm_core::vocab::DamageType;
    use gm_land::file::TileData;
    use gm_land::{Source, Tile};
    use gm_net::transport::{Identity, server_config};
    use std::path::Path;
    use std::sync::Arc;

    /// A zone's run on `world`, wild, nobody in it.
    pub(in crate::zone) fn a_run(world: ZoneWorld) -> Run {
        let identity = Identity::generate(&["localhost"]).unwrap();
        let endpoint = quinn::Endpoint::server(
            server_config(&identity).unwrap(),
            "127.0.0.1:0".parse().unwrap(),
        )
        .unwrap();
        let cfg = ZoneConfig {
            wild: true,
            ..ZoneConfig::default()
        };
        Run::start(cfg, Arc::new(world), endpoint, None)
    }

    /// A level land of 8,192 units a side: a newcomer's first spawn, `r1` (two spawns facing
    /// 90) in the south-west, `r2` (two facing 180) in the north-east, a door's arrival.
    fn rested_land(name: &str) -> ZoneWorld {
        land_of(name, |spawn| {
            [
                spawn([1000, 1000], 0, "\"first\" \"1\""),
                spawn([2000, 2000], 90, "\"rest\" \"r1\""),
                spawn([2100, 2000], 90, "\"rest\" \"r1\""),
                spawn([6000, 6000], 180, "\"rest\" \"r2\""),
                spawn([6100, 6000], 180, "\"rest\" \"r2\""),
                spawn([4000, 7000], 270, "\"rest\" \"from:door\""),
            ]
            .concat()
        })
    }

    /// A level land of 8,192 units a side, its places the spawns `places` writes with the
    /// spawn it is given (`at`, `angle`, its keys' line).
    fn land_of(
        name: &str,
        places: impl Fn(&dyn Fn([i32; 2], i32, &str) -> String) -> String,
    ) -> ZoneWorld {
        land_with_zones(name, Vec::new(), places)
    }

    /// [`land_of`] with the zones `zones`.
    pub(in crate::zone) fn land_with_zones(
        name: &str,
        zones: Vec<gm_land::regions::Zone>,
        places: impl Fn(&dyn Fn([i32; 2], i32, &str) -> String) -> String,
    ) -> ZoneWorld {
        let dir = std::env::temp_dir().join(format!("gm-rest-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let tiles = [[0, 0], [1, 0], [0, 1], [1, 1]]
            .map(|at| (Tile::flat(at, 4096, 64, 0).unwrap(), TileData::default()))
            .to_vec();
        let spawn = |at: [i32; 2], angle: i32, key: &str| {
            format!(
                "{{\n\"classname\" \"gm_spawn\"\n\"team\" \"0\"\n{key}\n\"origin\" \"{} {} 40\"\n\"angle\" \"{angle}\"\n}}\n",
                at[0], at[1]
            )
        };
        let places = places(&spawn);
        Source {
            side: 4096,
            spacing: 64,
            tiles,
            places,
            zones,
            ..Source::default()
        }
        .write(&dir)
        .unwrap();
        let (world, _) = ZoneWorld::load_land(&dir).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        world
    }

    /// A body of a preset at `at`, facing east.
    pub(in crate::zone) fn a_body(run: &mut Run, at: Vec3) -> EntityId {
        let build = run.zone.content.build("blade").unwrap().clone();
        run.zone.add_player_at(build, 1, at, 0.0)
    }

    /// The body falls where it stands, as a blow that kills it would leave it (gm-core's
    /// own bookkeeping of a death, and the event the zone reads).
    pub(in crate::zone) fn kill(run: &mut Run, id: EntityId) {
        let wait = run.zone.rate.ms_to_ticks(RESPAWN_MS);
        let now = run.zone.tick;
        let p = run.zone.player_mut(id).unwrap();
        (p.alive, p.health) = (false, 0);
        p.respawn_at = now.wrapping_add(wait);
        run.outcomes(vec![ZoneEvent::Killed {
            victim: id,
            killer: 0,
            kind: HitKind::Melee,
            dtype: DamageType::Slash,
            heavy: false,
            hurt_for: 0,
        }]);
    }

    /// The tick's stages until the body is up: where gm-core's respawn put it, and where
    /// and facing which way it stands once the zone has read the respawn.
    pub(in crate::zone) fn rise(run: &mut Run, id: EntityId) -> (Vec3, Vec3, f32) {
        for _ in 0..run.zone.rate.ms_to_ticks(RESPAWN_MS) + 8 {
            run.simulate();
            let events: Vec<ZoneEvent> = run.zone.events.drain(..).collect();
            let respawned = events
                .iter()
                .any(|e| matches!(e, ZoneEvent::Respawned(who) if *who == id));
            let put = run.zone.player(id).unwrap().mover.mv.origin;
            run.note_fights(&events);
            run.outcomes(events);
            if respawned {
                let p = run.zone.player(id).unwrap();
                assert!(p.alive);
                return (put, p.mover.mv.origin, p.mover.yaw);
            }
        }
        panic!("the body did not get up");
    }

    #[tokio::test]
    async fn on_land_a_body_gets_up_at_the_rest_place_nearest_to_where_it_fell() {
        let mut run = a_run(rested_land("nearest"));
        let keys: Vec<&str> = run
            .world
            .rest_places
            .iter()
            .map(|r| r.key.as_str())
            .collect();
        assert_eq!(keys, ["r1", "r2"], "the door's arrivals are no rest place");
        // Fell in the north-east: `r2`'s first spawn, facing as it faces.
        let id = a_body(&mut run, Vec3::new(5000.0, 5000.0, 40.0));
        kill(&mut run, id);
        let (put, at, yaw) = rise(&mut run, id);
        println!("fell at 5000,5000: the respawn put it at {put}, the zone at {at} facing {yaw}");
        assert_eq!((at, yaw), (Vec3::new(6000.0, 6000.0, 40.0), 180.0));
        // Fell in the south-west with somebody standing on `r1`'s first spawn: its second.
        let other = a_body(&mut run, Vec3::new(2000.0, 2000.0, 40.0));
        kill(&mut run, id);
        run.zone.player_mut(id).unwrap().mover.mv.origin = Vec3::new(2500.0, 2500.0, 40.0);
        run.fell_at.insert(id, Vec3::new(2500.0, 2500.0, 40.0));
        let (_, at, yaw) = rise(&mut run, id);
        assert_eq!((at, yaw), (Vec3::new(2100.0, 2000.0, 40.0), 90.0));
        // The one on `r1` fights: from 3,900,3,900 `r1` is nearer by 353 units, `r2` is as
        // near and out of the fight's reach.
        let now = run.zone.tick;
        run.zone.player_mut(other).unwrap().fought_at = Some(now);
        kill(&mut run, id);
        run.fell_at.insert(id, Vec3::new(3900.0, 3900.0, 40.0));
        let (_, at, _) = rise(&mut run, id);
        assert_eq!(at, Vec3::new(6000.0, 6000.0, 40.0));
    }

    #[tokio::test]
    async fn on_a_map_a_body_gets_up_where_gm_core_s_respawn_put_it() {
        // Today's town: no rest place, and the zone moves nobody that gets up.
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/maps/built/town.bsp"
        );
        let mut run = a_run(ZoneWorld::load(Path::new(path)).unwrap());
        assert!(run.world.rest_places.is_empty());
        let square = Vec3::new(0.0, -200.0, 64.0);
        let id = a_body(&mut run, square);
        kill(&mut run, id);
        let (put, at, yaw) = rise(&mut run, id);
        println!("the town: fell at {square}, got up at {at} facing {yaw}");
        assert_eq!(put, at, "the zone moved a body on a map");
        assert!(
            run.world
                .spawns
                .iter()
                .any(|s| (s.origin - at).truncate().length() <= 120.0),
            "at a spawn of the town (or a step beside it)"
        );
    }

    /// Where a body gets up on the test pair (`GM_TEST_LAND`, the land's directory as
    /// `gm-tools land build pair --out DIR` writes it): killed at three places, alone and
    /// with a fighter on the nearest rest place. Prints the table of WORLD.md 5.
    #[tokio::test]
    #[ignore = "a measurement: needs the built pair in GM_TEST_LAND"]
    async fn on_the_pair_a_body_gets_up_at_the_nearest_rest_place() {
        let dir = std::env::var("GM_TEST_LAND").expect("GM_TEST_LAND: the pair's directory");
        let (world, _) = ZoneWorld::load_land(Path::new(&dir)).unwrap();
        let mut run = a_run(world);
        println!("{} rest places", run.world.rest_places.len());
        let places = [
            (
                "the Great Square, by the Bell Tower",
                Vec3::new(300.0, 300.0, 900.0),
            ),
            (
                "the Quarry Hills road, 850 m east of the fork",
                Vec3::new(23466.0, 89994.0, 6000.0),
            ),
            (
                "the North Road, 59 m outside the North Gate",
                Vec3::new(0.0, 49400.0, 1300.0),
            ),
        ];
        for (name, fell) in places {
            for fight in [false, true] {
                let id = a_body(&mut run, fell);
                kill(&mut run, id);
                let nearest = rest_place_for(&run.world.rest_places, fell, &[])
                    .unwrap()
                    .middle;
                let fighter = fight.then(|| {
                    let f = a_body(&mut run, nearest.extend(fell.z));
                    let now = run.zone.tick;
                    run.zone.player_mut(f).unwrap().fought_at = Some(now);
                    f
                });
                let (put, at, yaw) = rise(&mut run, id);
                println!(
                    "{name}: fell at {:.0},{:.0}; {}got up at {:.0},{:.0},{:.0} facing {yaw:.1}, {:.0} units ({:.1} m) away; the respawn alone would have put it at {:.0},{:.0}",
                    fell.x,
                    fell.y,
                    if fight {
                        "a fighter on the nearest: "
                    } else {
                        ""
                    },
                    at.x,
                    at.y,
                    at.z,
                    (at - fell).truncate().length(),
                    (at - fell).truncate().length() / 32.0,
                    put.x,
                    put.y
                );
                run.zone.remove_player(id);
                if let Some(f) = fighter {
                    run.zone.remove_player(f);
                }
            }
        }
    }

    /// A body that changes its build where it stands (MATRIX.md 25, `Run::apply_build` ->
    /// `Zone::set_build`) is told as a `Respawned`, and so is a game master's respec
    /// (`Zone::respec_now`). Neither fell: on land it stays where it is (review RV2, F1).
    #[tokio::test]
    async fn on_land_a_change_of_build_leaves_the_body_where_it_stands() {
        let mut run = a_run(rested_land("build"));
        // In the open, 2,100 units from `r2` and 2,700 from `r1`.
        let id = a_body(&mut run, Vec3::new(4500.0, 4500.0, 40.0));
        for _ in 0..16 {
            run.simulate();
            let events: Vec<ZoneEvent> = run.zone.events.drain(..).collect();
            run.outcomes(events);
        }
        let stood = run.zone.player(id).unwrap().mover.mv.origin;
        let mut wanted = run.zone.player(id).unwrap().sheet.build.clone();
        wanted.attributes.agi -= 2;
        wanted.attributes.con += 2;
        assert!(
            run.zone.set_build(id, wanted).unwrap(),
            "the build is taken"
        );
        let events: Vec<ZoneEvent> = run.zone.events.drain(..).collect();
        assert!(events.contains(&ZoneEvent::Respawned(id)));
        run.outcomes(events);
        let p = run.zone.player(id).unwrap();
        println!(
            "a change of build at {stood}: the body stands at {}",
            p.mover.mv.origin
        );
        assert_eq!(
            p.mover.mv.origin, stood,
            "a change of build moved the body to a rest place"
        );
        // A game master's respec, the same way.
        let was = run.zone.player(id).unwrap().sheet.build.clone();
        let mut back = was.clone();
        back.attributes.agi += 2;
        back.attributes.con -= 2;
        run.zone.respec_now(id, back).unwrap();
        let events: Vec<ZoneEvent> = run.zone.events.drain(..).collect();
        run.outcomes(events);
        let p = run.zone.player(id).unwrap();
        println!(
            "a game master's respec at {stood}: the body stands at {}",
            p.mover.mv.origin
        );
        assert_eq!(
            p.mover.mv.origin, stood,
            "a game master's respec moved the body to a rest place"
        );
    }

    /// A character that leaves while down is saved at the rest spot it would get up at, not
    /// where it fell (review RV2, F5); once up, where it stands.
    #[tokio::test]
    async fn on_land_a_body_that_is_down_is_saved_at_its_rest_place() {
        let mut run = a_run(rested_land("saved"));
        let id = a_body(&mut run, Vec3::new(5000.0, 5000.0, 40.0));
        kill(&mut run, id);
        let p = run.zone.player(id).unwrap();
        let saved = saved_place(p, &run.fell_rest, &run.wading);
        println!("fell at 5000,5000: saved at {saved:?}");
        assert_eq!(saved, (Vec3::new(6000.0, 6000.0, 40.0), 180.0));
        let (_, at, yaw) = rise(&mut run, id);
        let p = run.zone.player(id).unwrap();
        assert!(run.fell_rest.is_empty());
        assert_eq!(saved_place(p, &run.fell_rest, &run.wading), (at, yaw));
    }

    /// A return to land whose spot a body stands on stands beside it, spread as arrivals are
    /// (the architect's, 2026-12-26; review RV2, F6); where it stood when it is free; at the
    /// rest place nearest to it when that is no place to stand.
    #[tokio::test]
    async fn on_land_a_return_whose_spot_is_taken_stands_beside_it() {
        let mut run = a_run(rested_land("beside"));
        let spot = Vec3::new(4500.0, 4500.0, 40.0);
        let (at, how) = run.land_return((spot, 33.0)).unwrap();
        assert_eq!((at, how), ((spot, 33.0), "left"));
        let other = a_body(&mut run, spot);
        let ((at, yaw), how) = run.land_return((spot, 33.0)).unwrap();
        println!("{spot} taken: {how} at {at} facing {yaw}");
        assert_eq!((how, yaw), ("beside", 33.0));
        let away = (at - spot).truncate().length();
        assert!(away > 0.0 && away <= 160.0, "beside it: {away} units off");
        let bb = Aabb::around(at, Hull::Player);
        assert!(!run.zone.player(other).unwrap().aabb().overlaps(&bb));
        // Under the ground: no place to stand, the rest place nearest to it (`r2`).
        let under = Vec3::new(4500.0, 4500.0, -500.0);
        let (at, how) = run.land_return((under, 33.0)).unwrap();
        assert_eq!(
            (at, how),
            ((Vec3::new(6000.0, 6000.0, 40.0), 180.0), "rest")
        );
        // No ground, and its nearest rest place (`r2`) farther than a saved place's reach:
        // no place (review RV8, finding 1; the Town map's places on the land were 3.2 km off).
        let far = Vec3::new(6000.0 + SAVED_PLACE_REACH + 64.0, 6000.0, 40.0);
        assert_eq!(run.land_return((far, 33.0)), None);
        let near = Vec3::new(6000.0 + SAVED_PLACE_REACH - 64.0, 6000.0, -500.0);
        assert_eq!(
            run.land_return((near, 33.0)).map(|(_, how)| how),
            Some("rest")
        );
    }

    /// Inside a zone of the land a saved place that is no open ground is put at the rest place
    /// nearest to it however far that is (review RV12, finding 2: the valley's Lower Farm lies
    /// up to 631 m from every rest place); outside every zone the reach still bounds it.
    #[tokio::test]
    async fn inside_a_zone_a_saved_place_far_from_every_rest_place_is_put_at_the_nearest() {
        let side = 6000 + 2 * SAVED_PLACE_REACH as i32;
        let zone = gm_land::regions::Zone {
            key: "valley".to_string(),
            outline: vec![[0, 0], [side, 0], [side, 8192], [0, 8192]],
            air: Vec::new(),
        };
        let run = a_run(land_with_zones("zoned", vec![zone], |spawn| {
            [
                spawn([1000, 1000], 0, "\"first\" \"1\""),
                spawn([6000, 6000], 180, "\"rest\" \"r2\""),
            ]
            .concat()
        }));
        let r2 = ((Vec3::new(6000.0, 6000.0, 40.0), 180.0), "rest");
        // In the zone, 512 m and more beyond `r2`, off the tiles (no ground): `r2`.
        let far = Vec3::new(6000.0 + SAVED_PLACE_REACH + 640.0, 6000.0, 40.0);
        assert_eq!(run.land_return((far, 33.0)), Some(r2));
        // Outside every zone as far: no place, as before.
        let out = Vec3::new(6000.0, 8192.0 + SAVED_PLACE_REACH + 640.0, 40.0);
        assert_eq!(run.land_return((out, 33.0)), None);
        // Outside every zone but within the reach: `r2`.
        let near_out = Vec3::new(6000.0, 8192.0 + 640.0, 40.0);
        assert_eq!(run.land_return((near_out, 33.0)), Some(r2));
    }

    fn place(key: &str, at: &[[f32; 2]]) -> RestPlace {
        let spawns: Vec<Spawn> = at
            .iter()
            .map(|p| Spawn {
                origin: Vec3::new(p[0], p[1], 40.0),
                yaw: 90.0,
                team: 0,
            })
            .collect();
        let sum: Vec2 = spawns.iter().map(|s| s.origin.truncate()).sum();
        RestPlace {
            key: key.into(),
            middle: sum / spawns.len() as f32,
            spawns,
        }
    }

    /// Three rest places on a line: `a` at 0, `b` at 4,000, `c` at 4,800 (its middle).
    fn line() -> Vec<RestPlace> {
        vec![
            place("a", &[[0.0, 0.0]]),
            place("b", &[[4000.0, 0.0]]),
            place("c", &[[4700.0, 0.0], [4900.0, 0.0]]),
        ]
    }

    fn key(places: &[RestPlace], fell: [f32; 3], fighters: &[[f32; 2]]) -> String {
        let fighters: Vec<Vec2> = fighters.iter().map(|f| Vec2::from(*f)).collect();
        rest_place_for(places, Vec3::from(fell), &fighters)
            .map(|r| r.key.clone())
            .unwrap_or_default()
    }

    #[test]
    fn a_body_gets_up_at_the_rest_place_nearest_on_the_ground_s_plane() {
        let places = line();
        assert_eq!(key(&places, [1000.0, 0.0, 40.0], &[]), "a");
        assert_eq!(key(&places, [3000.0, 0.0, 40.0], &[]), "b");
        // To a place's middle, not to its nearest spawn: 4,600 is 600 from `b` and 200
        // from `c`'s middle.
        assert_eq!(key(&places, [4600.0, 0.0, 40.0], &[]), "c");
        // On the plane: a fall from high above `a` is still nearest `a`.
        assert_eq!(key(&places, [1900.0, 0.0, 9000.0], &[]), "a");
        // Ties go to the first in the places' order.
        assert_eq!(key(&places, [2000.0, 0.0, 40.0], &[]), "a");
        assert!(rest_place_for(&[], Vec3::ZERO, &[]).is_none());
    }

    #[test]
    fn a_fight_s_reach_sends_the_body_to_another_as_near_and_no_farther() {
        let places = line();
        // A fight at `b`: from 4,200 `b` is 200 away, `c` 600: as near, and out of reach
        // (4,800 is 1,800 from the fighter at 3,000)...
        assert_eq!(key(&places, [4200.0, 0.0, 40.0], &[[3000.0, 0.0]]), "c");
        // ...but a fighter at 4,000 reaches both: the nearest, `b`.
        assert_eq!(key(&places, [4200.0, 0.0, 40.0], &[[4000.0, 0.0]]), "b");
        // From 2,500, `b` (1,500) is in the fight's reach and `a` (2,500) is as near
        // (within 1,536 more): `a`.
        assert_eq!(key(&places, [2500.0, 0.0, 40.0], &[[4100.0, 0.0]]), "a");
        // From 3,500, `a` (3,500) is not as near as `b` (500): `b`, fight or not.
        assert_eq!(key(&places, [3500.0, 0.0, 40.0], &[[4100.0, 0.0]]), "b");
        // A fighter beyond the reach of every place changes nothing.
        assert_eq!(key(&places, [3500.0, 0.0, 40.0], &[[2000.0, 3000.0]]), "b");
    }

    /// One that comes from a zone behind a door (the hub's record of its place is that
    /// zone's) stands at that door's spawns (W6's E4, WORLD.md 16): by the zone's id, or by
    /// its id to the first '-' (a copy of the zone); one with no place here that comes from no
    /// door arrives at the land's `first` spawns (the valley's Gateway).
    #[tokio::test]
    async fn on_land_one_that_comes_from_behind_a_door_stands_at_the_door() {
        // (The land's first spawn is a rest place's, as the first build's is the pair's.)
        let mut run = a_run(land_of("door", |spawn| {
            [
                spawn([6000, 6000], 180, "\"rest\" \"r2\""),
                spawn([1000, 1000], 0, "\"first\" \"1\""),
                spawn([4000, 7000], 270, "\"rest\" \"from:door\""),
            ]
            .concat()
        }));
        let door = Spawn {
            origin: Vec3::new(4000.0, 7000.0, 40.0),
            yaw: 270.0,
            team: 0,
        };
        assert_eq!(run.door_spawns("door"), [door]);
        assert_eq!(run.door_spawns("door-2"), [door]);
        assert!(run.door_spawns("dungeon").is_empty());
        let join = |from: Option<&str>| crate::net::HubJoin {
            character: 7,
            origin: None,
            from: from.map(str::to_string),
            play_seconds: 0,
            model: None,
            squad: Vec::new(),
            gear: gm_hub_proto::protocol::GearReading {
                seq: 1,
                gear: Default::default(),
                templates: Default::default(),
                stacks: Vec::new(),
                bar: vec![None; 4],
                essence: None,
                locked: 0,
                journey: gm_hub_proto::protocol::Journey {
                    passed: vec!["arrival".into(), "yard".into()],
                    bound: false,
                },
                build_seq: 0,
            },
            party: Default::default(),
            gm: false,
            build_seq: 0,
        };
        let (id, _, _) = run
            .place_arrival(None, 0, Some(&join(Some("door"))))
            .unwrap();
        let p = run.zone.player(id).unwrap();
        println!(
            "from the door's zone: {} facing {}",
            p.mover.mv.origin, p.mover.yaw
        );
        assert!(
            p.mover
                .mv
                .origin
                .truncate()
                .distance(door.origin.truncate())
                < 1.0
        );
        // One from a zone with no door here, and one with no place anywhere, arrive where
        // newcomers do (the land's `first` spawn), not round the land's first spawn.
        for from in [Some("arena"), None] {
            let (id, _, _) = run.place_arrival(None, 0, Some(&join(from))).unwrap();
            let p = run.zone.player(id).unwrap();
            println!("from {from:?}: {}", p.mover.mv.origin);
            let gateway = Vec2::new(1000.0, 1000.0);
            assert!(p.mover.mv.origin.truncate().distance(gateway) <= 160.0);
        }
    }

    /// On land a zone behind a door is entered at that door (W6's D6, WORLD.md 16): within
    /// the `gm_travel`'s reach on the ground's plane, for the zone and for a copy of it; a
    /// zone the land has no door to is entered from anywhere, as on a map.
    #[tokio::test]
    async fn on_land_a_zone_behind_a_door_is_entered_at_it() {
        let mut run = a_run(land_of("travel", |spawn| {
            spawn([1000, 1000], 0, "\"first\" \"1\"")
                + "{\n\"classname\" \"gm_travel\"\n\"to\" \"dungeon\"\n\"radius\" \"96\"\n\"origin\" \"4000 4000 40\"\n}\n"
        }));
        let at_door = a_body(&mut run, Vec3::new(4080.0, 4000.0, 40.0));
        let far = a_body(&mut run, Vec3::new(4200.0, 4000.0, 40.0));
        for to in ["dungeon", "dungeon-soldier"] {
            assert!(run.at_its_door(at_door, to), "{to} at the door");
            assert!(!run.at_its_door(far, to), "{to} 200 units off");
        }
        assert!(run.at_its_door(far, "arena"), "a zone with no door here");
        // The refusal names the door's place, not a copy's id (review RV8, finding 8).
        let door = run
            .doors_to("dungeon-soldier")
            .into_iter()
            .next()
            .map(|t| t.to);
        assert_eq!(door.as_deref(), Some("dungeon"));
    }

    /// A creature that falls on land has no rest spot worked out or kept for it; a human's
    /// body has both until it gets up (review RV6, 9).
    #[tokio::test]
    async fn on_land_only_a_human_s_fall_is_kept() {
        let mut run = a_run(land_of("falls", |spawn| {
            spawn([1000, 1000], 0, "\"rest\" \"r1\"")
                + "{\n\"classname\" \"gm_creature\"\n\"creature\" \"cutthroat\"\n\"encounter\" \"camp\"\n\"origin\" \"5000 5000 40\"\n}\n"
        }));
        let creatures = run.director.creatures_of(&run.zone, "camp");
        let (creature, _) = creatures.first().copied().expect("the camp's creature");
        let human = a_body(&mut run, Vec3::new(3000.0, 3000.0, 40.0));
        kill(&mut run, creature);
        kill(&mut run, human);
        assert!(!run.fell_at.contains_key(&creature) && !run.fell_rest.contains_key(&creature));
        assert!(run.fell_at.contains_key(&human) && run.fell_rest.contains_key(&human));
    }

    /// Peace for the unbound (W6's D4, WORLD.md 16): on land in a wild zone a body is at peace
    /// until it is bound; in a zone of teams nothing is set.
    #[tokio::test]
    async fn on_land_in_the_wild_the_unbound_are_at_peace() {
        let mut run = a_run(rested_land("peace"));
        let id = a_body(&mut run, Vec3::new(3000.0, 3000.0, 40.0));
        run.keep_the_peace(id, false);
        assert!(run.zone.player(id).unwrap().peaceful, "unbound");
        run.keep_the_peace(id, true);
        assert!(!run.zone.player(id).unwrap().peaceful, "bound");
        let identity = Identity::generate(&["localhost"]).unwrap();
        let endpoint = quinn::Endpoint::server(
            server_config(&identity).unwrap(),
            "127.0.0.1:0".parse().unwrap(),
        )
        .unwrap();
        let world = Arc::new(rested_land("peace-teams"));
        let mut teams = Run::start(ZoneConfig::default(), world, endpoint, None);
        let id = a_body(&mut teams, Vec3::new(3000.0, 3000.0, 40.0));
        teams.keep_the_peace(id, false);
        assert!(!teams.zone.player(id).unwrap().peaceful, "a zone of teams");
    }

    /// A wild zone that is a map keeps peace for the unbound only when it was started with
    /// `--peace-for-unbound` (the Dungeon on the land's journey stack, WORLD.md 16).
    #[tokio::test]
    async fn on_a_wild_map_the_unbound_are_at_peace_behind_the_switch() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/maps/built/vocab.bsp"
        );
        for switch in [false, true] {
            let mut run = a_run(ZoneWorld::load(Path::new(path)).unwrap());
            run.cfg.peace_for_unbound = switch;
            let id = a_body(&mut run, Vec3::new(0.0, 0.0, 40.0));
            run.keep_the_peace(id, false);
            assert_eq!(run.zone.player(id).unwrap().peaceful, switch, "unbound");
            run.keep_the_peace(id, true);
            assert!(!run.zone.player(id).unwrap().peaceful, "bound");
        }
    }

    /// A map zone given a claim that names another zone and a position there places the body at
    /// a spawn of its own, as before the hub named it (HUB.md 3.2, 2026-12-27).
    #[tokio::test]
    async fn on_a_map_a_claim_from_another_zone_arrives_at_a_spawn() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/maps/built/vocab.bsp"
        );
        let mut run = a_run(ZoneWorld::load(Path::new(path)).unwrap());
        let build = run.zone.content.build("blade").unwrap().clone();
        let state = gm_hub_proto::protocol::CharacterState {
            build,
            zone: Some("dungeon".into()),
            position: [10.0, 20.0, 30.0],
            yaw: 90.0,
            viewport: 0,
            play_seconds: 0,
        };
        let (origin, from) = crate::net::placed_in(&state, "town");
        assert_eq!((origin, from.as_deref()), (None, Some("dungeon")));
        let join = crate::net::HubJoin {
            character: 7,
            origin,
            from,
            play_seconds: 0,
            model: None,
            squad: Vec::new(),
            gear: gm_hub_proto::protocol::GearReading {
                seq: 1,
                gear: Default::default(),
                templates: Default::default(),
                stacks: Vec::new(),
                bar: vec![None; 4],
                essence: None,
                locked: 0,
                journey: gm_hub_proto::protocol::Journey {
                    passed: vec!["arrival".into(), "yard".into()],
                    bound: false,
                },
                build_seq: 0,
            },
            party: Default::default(),
            gm: false,
            build_seq: 0,
        };
        let (id, _, _) = run.place_arrival(None, 0, Some(&join)).unwrap();
        let at = run.zone.player(id).unwrap().mover.mv.origin;
        println!("a claim from the dungeon at 10,20,30 arrives at {at}");
        assert!(
            at.distance(Vec3::new(10.0, 20.0, 30.0)) > 64.0,
            "not at the other map's spot"
        );
        assert!(
            run.world
                .spawns
                .iter()
                .any(|s| s.origin.truncate().distance(at.truncate()) <= 160.0)
        );
    }

    /// docs/WORLD.md 16, "A gate that opens by the journey" (review RV13): a body found out of
    /// the zone of the land that its gates keep it in (it went round a gate, over a wall's
    /// end) is put back at the rest place of that zone nearest to it; one that may be there
    /// (bound: the Narrows are open to it) is left where it is.
    #[tokio::test]
    async fn one_found_beyond_a_gate_shut_to_it_is_put_back_inside() {
        let dir = std::env::temp_dir().join(format!("gm-keep-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let tiles = [[0, 0], [1, 0], [0, 1], [1, 1]]
            .map(|at| (Tile::flat(at, 4096, 64, 0).unwrap(), TileData::default()))
            .to_vec();
        let zone = |key: &str, x0: i32, x1: i32| gm_land::regions::Zone {
            key: key.into(),
            outline: vec![[x0, 0], [x1, 0], [x1, 8192], [x0, 8192]],
            air: Vec::new(),
        };
        let spawn = |x: i32, rest: &str| {
            format!(
                "{{\n\"classname\" \"gm_spawn\"\n\"rest\" \"{rest}\"\n\"origin\" \"{x} 2000 40\"\n\"angle\" \"0\"\n}}\n"
            )
        };
        let gate = "{\n\"classname\" \"gm_gate\"\n\"key\" \"narrows\"\n\"inside\" \"monastery_valley\"\n\"origin\" \"4096 2000 72\"\n\"size\" \"16 256 144\"\n}\n";
        Source {
            side: 4096,
            spacing: 64,
            tiles,
            zones: vec![
                zone("monastery_valley", 0, 4096),
                zone("lake_country", 4096, 8192),
            ],
            places: [spawn(2000, "r1"), spawn(6000, "r2"), gate.to_string()].concat(),
            ..Source::default()
        }
        .write(&dir)
        .unwrap();
        let (world, _) = ZoneWorld::load_land(&dir).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        let mut run = a_run(world);
        let beyond = Vec3::new(6000.0, 3000.0, 40.0);
        let id = a_body(&mut run, beyond);
        let (mut yard, in_yard) = crate::zone::practice::tests::a_yard(
            false,
            "soldier",
            gm_core::vocab::Mode::Action,
            "starter_sword",
        );
        run.hub_slots
            .insert(id, yard.hub_slots.remove(&in_yard).unwrap());
        // Bound: the Narrows are open to it, and the land beyond is its to walk.
        run.hub_slots.get_mut(&id).unwrap().journey = gm_net::control::Journey {
            passed: vec!["rite".into()],
            bound: true,
        };
        run.keep_inside();
        assert_eq!(run.zone.player(id).unwrap().mover.mv.origin, beyond);
        // Unbound: put back at the valley's rest place, the nearest inside.
        run.hub_slots.get_mut(&id).unwrap().journey = Default::default();
        run.keep_inside();
        let at = run.zone.player(id).unwrap().mover.mv.origin;
        assert!(
            at.truncate().distance(Vec2::new(2000.0, 2000.0)) <= 160.0,
            "{at}"
        );
        // And left there: it is inside now.
        run.keep_inside();
        assert_eq!(run.zone.player(id).unwrap().mover.mv.origin, at);
    }
}
