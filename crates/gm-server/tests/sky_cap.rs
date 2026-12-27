//! What the datagram's cap leaves of the open sky's choice (docs/WORLD.md 6; review RW2's tests
//! of its findings F1 and F4), and the full band by rank.
//! No network and no clock: a zone on a small land with a standing crowd, one session, its
//! snapshots built, decoded as its client decodes them and acknowledged at once.

use std::path::{Path, PathBuf};

use glam::Vec3;
use gm_core::sim::Zone;
use gm_core::tick::TickRate;
use gm_core::vocab::EntityId;
use gm_land::file::TileData;
use gm_land::{Source, Tile};
use gm_net::control::BodyKind;
use gm_net::snapshot::Snapshot;
use gm_server::ZoneWorld;
use gm_server::session::{PvsCache, Session, TickTable};
use gm_server::sky::OpenSky;

const CONTENT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");

/// Four level tiles of 4,096 units, one zone, one spawn.
fn small_land(dir: &Path) {
    let tiles = [[0, 0], [1, 0], [0, 1], [1, 1]]
        .map(|at| (Tile::flat(at, 4096, 64, 0).unwrap(), TileData::default()))
        .to_vec();
    let places = r#"
{
"classname" "info_player_start"
"origin" "6000 6000 40"
"angle" "90"
}
"#;
    Source {
        side: 4096,
        spacing: 64,
        tiles,
        zones: vec![gm_land::regions::Zone {
            key: "all".into(),
            outline: vec![[0, 0], [8192, 0], [8192, 8192], [0, 8192]],
            air: Vec::new(),
        }],
        places: places.into(),
        ..Source::default()
    }
    .write(dir)
    .unwrap();
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("gm-server-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// A session's link: a real connection on loopback, never written to here.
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

/// A zone on the small land: the viewer at the spawn and a crowd of `n` round it on a grid
/// 64 units apart, the nearest 192 units away (nobody within touch). `burn` ids are used up
/// first (bodies that came and left), so that the crowd's ids are a busy zone's: an id over
/// 127 is two bytes on the wire.
fn crowd(world: &ZoneWorld, n: usize, burn: usize) -> (Zone, EntityId, Vec<EntityId>) {
    let rate = TickRate::COMBAT;
    let pack = gm_content::load_dir(Path::new(CONTENT), rate).expect("content");
    let build = pack.build("blade").expect("the blade").clone();
    let mut zone = Zone::new(rate, 1, world.spawns.clone(), pack);
    let at = world.spawns[0].origin;
    for _ in 0..burn {
        let gone = zone.add_player_at(build.clone(), 0, at, 0.0);
        zone.remove_player(gone);
    }
    let me = zone.add_player_at(build.clone(), 0, at, 0.0);
    let mut ids = Vec::new();
    'grid: for ring in 3..40i32 {
        for i in -ring..=ring {
            for j in -ring..=ring {
                if i.abs().max(j.abs()) != ring {
                    continue;
                }
                if ids.len() == n {
                    break 'grid;
                }
                let p = at + Vec3::new(i as f32 * 64.0, j as f32 * 64.0, 0.0);
                ids.push(zone.add_player_at(build.clone(), 0, p, 0.0));
            }
        }
    }
    assert_eq!(ids.len(), n);
    (zone, me, ids)
}

/// The other bodies the client knows after each of `ticks` snapshots, and the largest
/// datagram. Every snapshot is acknowledged the moment it is built (the best network there
/// is), but for the ticks in `silent`, when no acknowledgement arrives. With `moving`, every
/// body of the crowd steps a unit to and fro a tick and turns a little, as a walking crowd's
/// records change every tick.
fn others_known(
    session: &mut Session,
    zone: &mut Zone,
    world: &ZoneWorld,
    crowd: &[EntityId],
    moving: bool,
    ticks: u32,
    silent: std::ops::Range<u32>,
) -> (Vec<usize>, usize) {
    let mut table = TickTable::default();
    let pvs = PvsCache::default();
    let sky = OpenSky::default();
    let mut client: Vec<Snapshot> = Vec::new();
    let mut known = Vec::new();
    let mut largest = 0;
    for tick in 1..=ticks {
        if moving {
            let step = if tick % 2 == 0 { 1.0 } else { -1.0 };
            for &id in crowd {
                let p = zone.player_mut(id).unwrap();
                p.mover.mv.origin.x += step;
                p.mover.yaw = (p.mover.yaw + 3.0).rem_euclid(360.0);
            }
        }
        table.rebuild(zone, world, &|_| BodyKind::Human);
        let bytes = session
            .build_snapshot(zone, world, &table, &pvs, tick, (&sky, &[]))
            .expect("a snapshot");
        largest = largest.max(bytes.len());
        if silent.contains(&tick) {
            // Lost on the way, with its acknowledgement.
            known.push(*known.last().unwrap_or(&0));
            continue;
        }
        let snap = Snapshot::decode(&bytes, |t| client.iter().find(|s| s.server_tick == t))
            .expect("the client reads it");
        known.push(snap.entities.iter().filter(|e| e.id != session.id).count());
        client.push(snap);
        session.on_ack(tick);
    }
    (known, largest)
}

/// The series as a line: the first twelve, then every 32nd.
fn line(known: &[usize]) -> String {
    let first: Vec<String> = known.iter().take(12).map(|k| k.to_string()).collect();
    let later: Vec<String> = known
        .iter()
        .enumerate()
        .filter(|(i, _)| *i >= 12 && (i + 1) % 32 == 0)
        .map(|(i, k)| format!("t{}:{k}", i + 1))
        .collect();
    format!("{} ... {}", first.join(" "), later.join(" "))
}

#[tokio::test]
async fn a_client_that_arrives_in_a_crowd_on_land_is_sent_the_crowd() {
    let dir = scratch("sky-cap");
    small_land(&dir);
    let (world, _) = ZoneWorld::load_land(&dir).unwrap();
    let (link, _endpoints, _ours) = a_link().await;
    let (control, _rx) = tokio::sync::mpsc::channel(8);
    let mut failed = Vec::new();
    // (the crowd, the ids used up before it, whether it moves)
    for (n, burn, moving) in [
        (60usize, 0usize, false),
        (96, 0, false),
        (96, 200, false),
        (80, 200, true),
        (88, 200, true),
        (96, 200, true),
        (200, 200, true),
    ] {
        let (mut zone, me, ids) = crowd(&world, n, burn);
        let mut session = Session::new(me, "late".into(), link.clone(), control.clone());
        let (known, largest) =
            others_known(&mut session, &mut zone, &world, &ids, moving, 192, 0..0);
        let chosen = n.min(96);
        println!(
            "arrival: crowd {n}, ids from {}, moving {moving}: others known a snapshot: {} \
             (the open sky chose {chosen}); largest datagram {largest} bytes; oversize drops {}",
            burn + 2,
            line(&known),
            session.oversize_drops
        );
        if *known.last().unwrap() != chosen {
            failed.push(format!(
                "crowd {n}, ids from {}, moving {moving}: after 192 snapshots (3 s), each \
                 acknowledged at once, the client knows {} of the {chosen} bodies chosen for it",
                burn + 2,
                known.last().unwrap()
            ));
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("; "));
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn a_client_in_a_crowd_on_land_whose_acks_stop_for_a_second_is_sent_the_crowd_again() {
    let dir = scratch("sky-cap-silence");
    small_land(&dir);
    let (world, _) = ZoneWorld::load_land(&dir).unwrap();
    let (link, _endpoints, _ours) = a_link().await;
    let (control, _rx) = tokio::sync::mpsc::channel(8);
    // The crowd gathers round a client that is there first, twelve a tick (so its baseline
    // grows with them and every datagram fits); then 70 ticks (1.1 s) of its snapshots and
    // acknowledgements are lost; then the network is perfect again.
    let (mut zone, me, ids) = crowd(&world, 96, 200);
    let mut session = Session::new(me, "early".into(), link.clone(), control.clone());
    let home: Vec<Vec3> = ids
        .iter()
        .map(|id| zone.player(*id).unwrap().mover.mv.origin)
        .collect();
    for id in &ids {
        // Beyond the far radius until its turn (7,900 units away).
        zone.player_mut(*id).unwrap().mover.mv.origin = Vec3::new(300.0, 300.0, 40.0);
    }
    let mut table = TickTable::default();
    let pvs = PvsCache::default();
    let sky = OpenSky::default();
    let mut client: Vec<Snapshot> = Vec::new();
    let mut known = Vec::new();
    for tick in 1..=400u32 {
        for (k, id) in ids.iter().enumerate() {
            let p = zone.player_mut(*id).unwrap();
            if k < tick as usize * 12 {
                p.mover.mv.origin = home[k] + Vec3::X * if tick % 2 == 0 { 1.0 } else { -1.0 };
                p.mover.yaw = (p.mover.yaw + 3.0).rem_euclid(360.0);
            }
        }
        table.rebuild(&zone, &world, &|_| BodyKind::Human);
        let bytes = session
            .build_snapshot(&zone, &world, &table, &pvs, tick, (&sky, &[]))
            .expect("a snapshot");
        if (100..170).contains(&tick) {
            known.push(*known.last().unwrap());
            continue;
        }
        let snap = Snapshot::decode(&bytes, |t| client.iter().find(|s| s.server_tick == t))
            .expect("the client reads it");
        known.push(snap.entities.iter().filter(|e| e.id != me).count());
        client.push(snap);
        session.on_ack(tick);
    }
    let at = |t: usize| known[t - 1];
    println!(
        "silence: others known at tick 20: {}, 99: {}, 170: {}, 180: {}, 200: {}, 300: {}, \
         400: {}; oversize drops {}",
        at(20),
        at(99),
        at(170),
        at(180),
        at(200),
        at(300),
        at(400),
        session.oversize_drops
    );
    assert_eq!(at(99), 96, "before the silence it knows the crowd");
    assert_eq!(
        at(400),
        96,
        "230 ticks (3.6 s) after the network came back the client knows {} of the 96 bodies \
         round it",
        at(400)
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn a_party_member_who_comes_into_sight_across_a_melee_is_sent() {
    let dir = scratch("sky-cap-party");
    small_land(&dir);
    let (world, _) = ZoneWorld::load_land(&dir).unwrap();
    let (link, _endpoints, _ours) = a_link().await;
    let (control, _rx) = tokio::sync::mpsc::channel(8);
    // A melee round the client: 130 bodies 40 units apart, 24 of them within touch, every
    // one stepping, turning, nodding and changing its stance every tick (ten bytes a record).
    // They gather six a tick, so the client's baseline holds them. Its one party member
    // walks into the far radius at tick 150, 2,000 units east, and goes north 5 units a
    // tick: the open sky chooses it before the nearest (WORLD.md 6).
    let rate = TickRate::COMBAT;
    let pack = gm_content::load_dir(Path::new(CONTENT), rate).expect("content");
    let build = pack.build("blade").expect("the blade").clone();
    let mut zone = Zone::new(rate, 1, world.spawns.clone(), pack);
    let at = world.spawns[0].origin;
    let away = Vec3::new(300.0, 300.0, 40.0);
    for _ in 0..200 {
        let gone = zone.add_player_at(build.clone(), 0, at, 0.0);
        zone.remove_player(gone);
    }
    let me = zone.add_player_at(build.clone(), 0, at, 0.0);
    let friend = zone.add_player_at(build.clone(), 0, away, 0.0);
    zone.set_party(me, 7);
    zone.set_party(friend, 7);
    let mut home = Vec::new();
    'grid: for ring in 1..40i32 {
        for i in -ring..=ring {
            for j in -ring..=ring {
                if i.abs().max(j.abs()) == ring {
                    if home.len() == 130 {
                        break 'grid;
                    }
                    home.push(at + Vec3::new(i as f32 * 40.0, j as f32 * 40.0, 0.0));
                }
            }
        }
    }
    let crowd: Vec<EntityId> = home
        .iter()
        .map(|_| zone.add_player_at(build.clone(), 0, away, 0.0))
        .collect();
    let mut session = Session::new(me, "one of two".into(), link.clone(), control.clone());
    let mut table = TickTable::default();
    let pvs = PvsCache::default();
    let sky = OpenSky::default();
    let mut client: Vec<Snapshot> = Vec::new();
    let (mut first_known, mut known_ticks, mut worst, mut over) = (None, 0u32, 0.0f32, 0u32);
    let mut last_drops = 0;
    for tick in 1..=600u32 {
        let odd = if tick % 2 == 0 { 1.0 } else { -1.0 };
        for (k, id) in crowd.iter().enumerate() {
            if k < tick as usize * 6 {
                let p = zone.player_mut(*id).unwrap();
                p.mover.mv.origin = home[k] + Vec3::new(odd, -odd, 0.0);
                p.mover.yaw = (p.mover.yaw + 3.0).rem_euclid(360.0);
                p.mover.pitch = 5.0 * odd;
                p.anim = if tick % 2 == 0 { 0 } else { 1 };
            }
        }
        let truth = at + Vec3::new(2000.0, 5.0 * (tick as f32 - 150.0), 0.0);
        if tick >= 150 {
            zone.player_mut(friend).unwrap().mover.mv.origin = truth;
        }
        table.rebuild(&zone, &world, &|_| BodyKind::Human);
        let bytes = session
            .build_snapshot(&zone, &world, &table, &pvs, tick, (&sky, &[]))
            .expect("a snapshot");
        assert!(bytes.len() <= gm_net::MAX_DATAGRAM_PAYLOAD);
        over += u32::from(session.oversize_drops > last_drops);
        last_drops = session.oversize_drops;
        let snap = Snapshot::decode(&bytes, |t| client.iter().find(|s| s.server_tick == t))
            .expect("the client reads it");
        if tick >= 150 {
            match snap.find(friend) {
                Some(e) => {
                    first_known.get_or_insert(tick);
                    known_ticks += 1;
                    let told = Vec3::from(gm_net::quant::dequantize_pos3(e.pos));
                    worst = worst.max((told - truth).length());
                }
                None => worst = f32::INFINITY,
            }
        }
        client.push(snap);
        session.on_ack(tick);
    }
    println!(
        "the party member, in sight from tick 150 to 600: first known to the client at tick \
         {first_known:?}, known in {known_ticks} of 451 snapshots, at worst {worst:.0} units \
         from where it is (30 is a far band's six ticks); the cap dropped records in {over} of \
         600 snapshots, {} in all",
        session.oversize_drops
    );
    assert!(
        first_known.is_some_and(|t| t <= 160) && worst <= 120.0,
        "its one party member, chosen first by the open sky, was first known at {first_known:?} \
         and at worst {worst:.0} units from where it was"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// The full band by rank (`OpenSky::full`, `gm-server --sky-full N`; WORLD.md 6): of 60
/// walking bodies, all within the full-rate band, the nearest 32 are listed every tick and the
/// other 28 every second tick; by distance alone, all 60 every tick.
#[tokio::test]
async fn the_full_band_by_rank_lists_the_nearest_every_tick_and_the_rest_every_second() {
    let dir = scratch("sky-full");
    small_land(&dir);
    let (world, _) = ZoneWorld::load_land(&dir).unwrap();
    let (link, _endpoints, _ours) = a_link().await;
    let (control, _rx) = tokio::sync::mpsc::channel(8);
    let mut bytes_a_snapshot = Vec::new();
    for full in [0usize, 32] {
        let (mut zone, me, ids) = crowd(&world, 60, 200);
        let mut session = Session::new(me, "ranked".into(), link.clone(), control.clone());
        let sky = OpenSky {
            full,
            ..OpenSky::default()
        };
        let eye = zone.player(me).unwrap().mover.eye();
        let mut by_distance = ids.clone();
        by_distance.sort_by(|a, b| {
            let d = |id: &EntityId| (zone.player(*id).unwrap().mover.mv.origin - eye).length();
            d(a).total_cmp(&d(b))
        });
        let mut table = TickTable::default();
        let pvs = PvsCache::default();
        let mut client: Vec<Snapshot> = Vec::new();
        // How many of the last 64 snapshots listed each body (a walking body's record changes
        // every tick, so a record unlike its baseline's was listed), and their bytes.
        let mut listed: std::collections::HashMap<EntityId, u32> = Default::default();
        let mut bytes_sum = 0;
        for tick in 1..=128u32 {
            let step = if tick % 2 == 0 { 1.0 } else { -1.0 };
            for &id in &ids {
                let p = zone.player_mut(id).unwrap();
                p.mover.mv.origin.x += step;
                p.mover.yaw = (p.mover.yaw + 3.0).rem_euclid(360.0);
            }
            table.rebuild(&zone, &world, &|_| BodyKind::Human);
            let bytes = session
                .build_snapshot(&zone, &world, &table, &pvs, tick, (&sky, &[]))
                .expect("a snapshot");
            let snap = Snapshot::decode(&bytes, |t| client.iter().find(|s| s.server_tick == t))
                .expect("the client reads it");
            if tick > 64 {
                let base = client
                    .iter()
                    .find(|s| s.server_tick == snap.baseline_tick)
                    .expect("its baseline");
                for e in snap.entities.iter().filter(|e| e.id != me) {
                    if base.find(e.id) != Some(e) {
                        *listed.entry(e.id).or_default() += 1;
                    }
                }
                bytes_sum += bytes.len();
            }
            client.push(snap);
            session.on_ack(tick);
        }
        let every: Vec<u32> = by_distance
            .iter()
            .map(|id| listed.get(id).copied().unwrap_or(0))
            .collect();
        println!(
            "full band by rank {full}: of 60 bodies by distance, listed in the last 64 \
             snapshots: {every:?}; {} bytes a snapshot",
            bytes_sum / 64
        );
        let (near, rest) = every.split_at(if full == 0 { 60 } else { full });
        assert!(near.iter().all(|n| *n == 64), "the nearest every tick");
        assert!(
            rest.iter().all(|n| *n == 32),
            "the others every second tick"
        );
        bytes_a_snapshot.push(bytes_sum / 64);
    }
    assert!(bytes_a_snapshot[1] < bytes_a_snapshot[0]);
    let _ = std::fs::remove_dir_all(&dir);
}
