//! Review RW2: who a client on a map is sent, against the rule as it stood before the zone's
//! world became a map or a land (`session.rs` at 9f4b85e5, lines 477 to 519, written out
//! below). No test of the suite pins it: they ask for "at least one other" or "at least ten".
//! No network: a zone on the dungeon (its PVS hides half of it), bodies scattered over it,
//! each one's first snapshot built, decoded, and compared with the old rule body by body.

use std::collections::BTreeMap;
use std::path::Path;

use glam::Vec3;
use gm_bsp::Bsp;
use gm_core::rng::Rng;
use gm_core::sim::Zone;
use gm_core::status::StatusSlot;
use gm_core::tick::TickRate;
use gm_core::trace::{CollisionWorld, Contents, Hull};
use gm_core::vocab::{EntityId, Status};
use gm_net::control::BodyKind;
use gm_net::snapshot::Snapshot;
use gm_server::ZoneWorld;
use gm_server::session::{PvsCache, Session, TOUCH_DIST, TickTable};
use gm_server::sky::OpenSky;

const CONTENT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
const DUNGEON: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../assets/maps/built/dungeon.bsp"
);

async fn a_link() -> (gm_net::link::Link, Vec<quinn::Endpoint>, quinn::Connection) {
    use gm_net::transport::{Identity, SERVER_NAME, client_config, server_config};
    let identity = Identity::generate(&["localhost"]).unwrap();
    let server = quinn::Endpoint::server(
        server_config(&identity).unwrap(),
        "127.0.0.1:0".parse().unwrap(),
    )
    .unwrap();
    let addr = server.local_addr().unwrap();
    let mut client = quinn::Endpoint::client("127.0.0.1:0".parse().unwrap()).unwrap();
    client.set_default_client_config(client_config(std::slice::from_ref(&identity.cert)).unwrap());
    let connecting = client.connect(addr, SERVER_NAME).unwrap();
    let (theirs, ours) = tokio::join!(
        async { server.accept().await.unwrap().await.unwrap() },
        async { connecting.await.unwrap() }
    );
    (theirs.into(), vec![server, client], ours)
}

#[tokio::test]
async fn on_a_map_a_client_is_sent_whom_the_rule_before_the_refactor_sent() {
    let world = ZoneWorld::load(Path::new(DUNGEON)).expect("dungeon.bsp is built");
    let bsp = world.bsp();
    let rate = TickRate::COMBAT;
    let pack = gm_content::load_dir(Path::new(CONTENT), rate).expect("content");
    let build = pack.build("blade").expect("the blade").clone();
    let (link, _endpoints, _ours) = a_link().await;
    let (control, _rx) = tokio::sync::mpsc::channel(8);
    let mut rng = Rng::new(0x0052_5732);
    let (mut by_pvs, mut by_stealth, mut by_touch, mut by_owner, mut sent, mut pairs) =
        (0, 0, 0, 0, 0, 0);
    for round in 0..12 {
        // Bodies at open places round the map's spawns and posts; some stand beside another
        // (within touch), every fifth is stealthed (seen within 60 units), the last six
        // are companions of the first six.
        let mut zone = Zone::new(rate, 1 + round, world.spawns.clone(), pack.clone());
        let mut seeds: Vec<Vec3> = world.spawns.iter().map(|s| s.origin).collect();
        seeds.extend(world.creature_posts.iter().map(|p| p.origin));
        let mut ids: Vec<EntityId> = Vec::new();
        let mut tries = 0;
        while ids.len() < 36 && tries < 20_000 {
            tries += 1;
            let near = if ids.len() % 3 == 2 {
                zone.player(*ids.last().unwrap()).unwrap().mover.mv.origin
                    + Vec3::new(rng.range_f32(-90.0, 90.0), rng.range_f32(-90.0, 90.0), 0.0)
            } else {
                seeds[rng.below(seeds.len() as u32) as usize]
                    + Vec3::new(
                        rng.range_f32(-700.0, 700.0),
                        rng.range_f32(-700.0, 700.0),
                        rng.range_f32(-40.0, 120.0),
                    )
            };
            if bsp.point_contents(Hull::Player, near) != Contents::Empty {
                continue;
            }
            let id = zone.add_player_at(build.clone(), 0, near, rng.range_f32(0.0, 360.0));
            if ids.len() % 5 == 4 {
                zone.player_mut(id).unwrap().mover.statuses.slots[0] = StatusSlot {
                    status: Some(Status::Stealth),
                    until: u32::MAX / 2,
                    magnitude: 60.0,
                    stacks: 1,
                    source: 0,
                    dispellable: true,
                };
            }
            ids.push(id);
        }
        assert_eq!(ids.len(), 36, "room for 36 bodies on the dungeon");
        let owner: BTreeMap<EntityId, EntityId> = (0..6).map(|k| (ids[30 + k], ids[k])).collect();
        let kind = |id: EntityId| match owner.get(&id) {
            Some(&owner) => BodyKind::Companion { owner },
            None => BodyKind::Human,
        };
        let mut table = TickTable::default();
        table.rebuild(&zone, &world, &kind);
        let mut pvs = PvsCache::default();
        for &id in &ids {
            pvs.prepare(
                bsp,
                bsp.leaf_for_point(zone.player(id).unwrap().mover.eye()),
            );
        }
        let sky = OpenSky::default();
        for &me in &ids {
            let mut session = Session::new(me, "one".into(), link.clone(), control.clone());
            let bytes = session
                .build_snapshot(&zone, &world, &table, &pvs, 1, (&sky, &[]))
                .expect("a snapshot");
            assert_eq!(session.oversize_drops, 0, "36 bodies fit a datagram");
            let snap = Snapshot::decode(&bytes, |_| None).expect("a full snapshot");
            let got: Vec<EntityId> = snap
                .entities
                .iter()
                .map(|e| e.id)
                .filter(|id| *id != me)
                .collect();
            // The rule as it stood (9f4b85e5, session.rs 426-435 and 477-519), not commanding.
            let eye = zone.player(me).unwrap().mover.eye();
            let my_leaf = bsp.leaf_for_point(eye);
            let row = if my_leaf == 0 {
                Vec::new()
            } else {
                bsp.decompress_pvs(my_leaf)
            };
            let see_all = my_leaf == 0 || row.is_empty();
            let mut want = Vec::new();
            for e in &table.entries {
                if e.id == me {
                    continue;
                }
                let dist = (e.origin - eye).length();
                let visible =
                    see_all || Bsp::leaf_in_pvs(&row, e.leaf) || Bsp::leaf_in_pvs(&row, e.leaf_top);
                let mine = e.owner == me;
                pairs += 1;
                if !mine && dist > TOUCH_DIST && (!visible || dist > e.stealth) {
                    by_pvs += u32::from(!visible);
                    by_stealth += u32::from(visible && dist > e.stealth);
                    continue;
                }
                by_touch +=
                    u32::from(!mine && dist <= TOUCH_DIST && (!visible || dist > e.stealth));
                by_owner += u32::from(mine && dist > TOUCH_DIST && (!visible || dist > e.stealth));
                sent += 1;
                want.push(e.id);
            }
            assert_eq!(got, want, "round {round}, the client of body {me}");
        }
    }
    println!(
        "{pairs} pairs of a client and another body on the dungeon: {sent} sent; {by_pvs} hidden \
         by the PVS, {by_stealth} by stealth; {by_touch} sent only for being within touch, \
         {by_owner} only for being the client's companion: the same as the rule before"
    );
    // Every clause of the rule decided something: the comparison is not empty.
    for (clause, n) in [
        ("the PVS", by_pvs),
        ("stealth", by_stealth),
        ("touch", by_touch),
        ("a companion", by_owner),
    ] {
        assert!(n > 0, "{clause} decided no pair: the test's crowd is wrong");
    }
}

/// One who hides (MATRIX.md 8) leaves the snapshots of whoever stands farther off than his
/// radius. In the tick of his cast he is sent once more to a client that had him, as he is in
/// that tick, so that the client sees the cast begin and draws the smoke where he stood; a
/// client that never had him is sent nothing of him, and the next tick nobody out there is.
#[tokio::test]
async fn one_who_hides_is_sent_in_his_cast_to_whoever_had_him_and_then_no_more() {
    let world = ZoneWorld::load(Path::new(DUNGEON)).expect("dungeon.bsp is built");
    let bsp = world.bsp();
    let rate = TickRate::COMBAT;
    let pack = gm_content::load_dir(Path::new(CONTENT), rate).expect("content");
    let build = pack.build("blade").expect("the blade").clone();
    let (link, _endpoints, _ours) = a_link().await;
    let (control, _rx) = tokio::sync::mpsc::channel(8);
    // Two open places 300 units apart, each in the other's sight.
    let open = |at: Vec3| bsp.point_contents(Hull::Player, at) == Contents::Empty;
    let sees = |from: Vec3, to: Vec3| {
        let leaf = bsp.leaf_for_point(from + Vec3::Z * 46.0);
        leaf != 0 && Bsp::leaf_in_pvs(&bsp.decompress_pvs(leaf), bsp.leaf_for_point(to))
    };
    let (a, b) = world
        .spawns
        .iter()
        .flat_map(|s| (0..16).map(move |k| (s.origin, k as f32 * std::f32::consts::TAU / 16.0)))
        .map(|(a, turn)| (a, a + Vec3::new(turn.cos(), turn.sin(), 0.0) * 300.0))
        .find(|&(a, b)| open(a) && open(b) && sees(a, b) && sees(b, a))
        .expect("two places in sight of each other");
    let mut zone = Zone::new(rate, 7, world.spawns.clone(), pack.clone());
    let watcher = zone.add_player_at(build.clone(), 0, a, 0.0);
    let hider = zone.add_player_at(build.clone(), 0, b, 0.0);
    let kind = |_: EntityId| BodyKind::Human;
    let mut pvs = PvsCache::default();
    pvs.prepare(
        bsp,
        bsp.leaf_for_point(zone.player(watcher).unwrap().mover.eye()),
    );
    let sky = OpenSky::default();
    // What a session of the watcher is sent of the hider in a tick: his stance, if anything.
    let sent = |session: &mut Session, zone: &Zone, tick: u32| {
        let mut table = TickTable::default();
        table.rebuild(zone, &world, &kind);
        let bytes = session
            .build_snapshot(zone, &world, &table, &pvs, tick, (&sky, &[]))
            .expect("a snapshot");
        let snap = Snapshot::decode(&bytes, |_| None).expect("a full snapshot");
        snap.find(hider).map(|e| e.anim)
    };
    let mut knew = Session::new(watcher, "one".into(), link.clone(), control.clone());
    assert!(sent(&mut knew, &zone, 1).is_some(), "in plain sight");

    // He hides: the status with its radius of 256, and his cast's one tick.
    let him = zone.player_mut(hider).unwrap();
    him.mover.statuses.slots[0] = StatusSlot {
        status: Some(Status::Stealth),
        until: u32::MAX / 2,
        magnitude: 256.0,
        stacks: 1,
        source: 0,
        dispellable: true,
    };
    him.anim = gm_core::sim::anim::CAST;
    assert_eq!(sent(&mut knew, &zone, 2), Some(gm_core::sim::anim::CAST));
    let mut new = Session::new(watcher, "one".into(), link.clone(), control.clone());
    assert_eq!(sent(&mut new, &zone, 2), None, "one that never had him");

    // The cast is over: gone for both, and a later cast of his brings him back to neither.
    zone.player_mut(hider).unwrap().anim = gm_core::sim::anim::IDLE;
    assert_eq!(sent(&mut knew, &zone, 3), None);
    assert_eq!(sent(&mut new, &zone, 3), None);
    zone.player_mut(hider).unwrap().anim = gm_core::sim::anim::CAST;
    assert_eq!(sent(&mut knew, &zone, 4), None, "he was not in the last");
}
