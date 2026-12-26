//! A scene over the protocol (docs/SCENES.md 4, 5): a zone, two connected clients. One
//! (a game master, by the zone's own list) has a row played before his body: he is told
//! of the scene, his own record says he is held, his prediction holds and counts no
//! unexplained correction as he is put on his mark, and what he presses moves him
//! nowhere; the other is told nothing and sees a body that was put, not one that
//! glided, with the flag of a held one. He leaves the watching, the scene is over
//! (nobody watches), and he walks again.

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use bytes::Bytes;
use glam::Vec3;
use gm_bsp::Bsp;
use gm_core::build::Sheet;
use gm_core::scene::{
    Beat, BeatKind, Ending, Face, Mark, MarkSet, NO_MARK, Part, Role, SceneDef, Start,
};
use gm_core::sim::{Input, anim};
use gm_core::tick::TickRate;
use gm_net::PROTOCOL_VERSION;
use gm_net::client::ClientState;
use gm_net::control::{self, FromClient, FromZone, GmOp};
use gm_net::snapshot::flags;
use gm_net::transport::{Identity, SERVER_NAME, client_config, server_config};
use gm_server::{ZoneConfig, ZoneWorld};

const MAP: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../assets/maps/built/test_room.bsp"
);

/// A row of the test's own: one mark 46 before the anchor, he kneels from 0.1 on, and it
/// lasts five seconds unless it is left.
fn bow() -> SceneDef {
    SceneDef {
        key: "bow".into(),
        lasts: 5.0,
        sets: vec![MarkSet {
            name: String::new(),
            marks: [0.0, 40.0, -40.0, 80.0, -80.0]
                .map(|y| Mark {
                    at: [46.0, y],
                    face: Face::Anchor,
                })
                .to_vec(),
            squad: Vec::new(),
        }],
        beats: vec![Beat {
            at: 0.1,
            kind: BeatKind::Pose {
                who: Role::Opener,
                stance: anim::KNEEL,
                clip: String::new(),
                secs: 0.0,
            },
        }],
        ..SceneDef::default()
    }
}

/// One connected client: its control stream both ways, and its prediction.
struct Wire {
    conn: quinn::Connection,
    send: quinn::SendStream,
    recv: control::Reader,
    client: ClientState,
    entity: u32,
}

async fn join(addr: std::net::SocketAddr, identity: &Identity, name: &str, rate: TickRate) -> Wire {
    let mut endpoint = quinn::Endpoint::client("127.0.0.1:0".parse().unwrap()).unwrap();
    endpoint
        .set_default_client_config(client_config(std::slice::from_ref(&identity.cert)).unwrap());
    let conn = endpoint.connect(addr, SERVER_NAME).unwrap().await.unwrap();
    let (mut send, recv) = conn.open_bi().await.unwrap();
    let mut recv = control::Reader::new(recv);
    let hello = FromClient::Hello {
        version: PROTOCOL_VERSION as u16,
        name: name.into(),
        token: Vec::new(),
        build: None,
        team: 0,
    };
    control::send(&mut send, &hello).await.unwrap();
    let Some(FromZone::Welcome { entity, .. }) = recv.recv().await.unwrap() else {
        panic!("no welcome");
    };
    let Some(FromZone::Content {
        pack, own, team, ..
    }) = recv.recv().await.unwrap()
    else {
        panic!("no content");
    };
    assert!(
        pack.scenes.iter().any(|s| s.key == "bow"),
        "the rows come with the content"
    );
    let client = ClientState::new(entity, rate, Sheet::new(own, &pack, team));
    Wire {
        conn,
        send,
        recv,
        client,
        entity,
    }
}

/// What the test saw.
#[derive(Default)]
struct Seen {
    start: Option<Start>,
    ended: Option<Ending>,
    /// The other client was told of a scene.
    told_other: bool,
    /// While held: how far the own body was from its seat a second in, and how far it
    /// had moved by then though a key was down.
    off_seat: Option<f32>,
    /// What the other saw of him then: the flags of his record, and how far the body it
    /// drew ever was from both the place he stood at and his seat (a glide shows here).
    others_flags: u16,
    glided: f32,
    /// After the end: how far he walked.
    walked: f32,
    unexplained: u64,
}

async fn play(rate: TickRate) -> Seen {
    let identity = Identity::generate(&["localhost"]).unwrap();
    let mut world = ZoneWorld::load(Path::new(MAP)).unwrap();
    world.spawns.truncate(1);
    let spawn = world.spawns[0];
    let bsp = Arc::new(Bsp::load(Path::new(MAP)).unwrap());
    let listen = "127.0.0.1:0".parse().unwrap();
    let endpoint = quinn::Endpoint::server(server_config(&identity).unwrap(), listen).unwrap();
    let addr = endpoint.local_addr().unwrap();
    let mut cfg = ZoneConfig {
        rate,
        gm_names: vec!["Master".into()],
        ..ZoneConfig::default()
    };
    cfg.content.scenes.push(bow());
    let zone = tokio::spawn(gm_server::run(
        cfg,
        Arc::new(world),
        endpoint,
        std::future::pending(),
    ));
    let mut master = join(addr, &identity, "Master", rate).await;
    let mut other = join(addr, &identity, "Onlooker", rate).await;

    let mut seen = Seen::default();
    let mut next = tokio::time::Instant::now();
    let give_up = Instant::now() + Duration::from_secs(30);
    let (mut asked, mut began, mut left, mut over) =
        (false, None::<Instant>, false, None::<Instant>);
    let mut stood = Vec3::ZERO;
    let mut settled = None::<Instant>;
    loop {
        assert!(Instant::now() < give_up, "the scene did not run its course");
        tokio::select! {
            _ = tokio::time::sleep_until(next) => {
                next += rate.period();
                // Both have come in and stand on the ground: half a second after the second
                // has its first snapshot the game master says his word.
                let synced = master.client.synced() && other.client.synced();
                if synced && settled.is_none() {
                    settled = Some(Instant::now());
                }
                let ready = settled.is_some_and(|at| at.elapsed() > Duration::from_millis(500));
                if ready && !asked {
                    asked = true;
                    let word = FromClient::Gm(GmOp::Scene { key: "bow".into() });
                    control::send(&mut master.send, &word).await.unwrap();
                }
                // He stands until the scene has begun, and holds a key down from then on.
                let walks = began.is_some();
                for (n, wire) in [&mut master, &mut other].into_iter().enumerate() {
                    let forward = if walks && n == 0 { 1.0 } else { 0.0 };
                    // (After the scene he walks west, where the room is open.)
                    let yaw = if over.is_some() { 180.0 } else { spawn.yaw };
                    let input = Input { yaw, forward, ..Input::default() };
                    let frame = wire.client.local_tick(bsp.as_ref(), input);
                    wire.conn.send_datagram(Bytes::from(frame.encode())).unwrap();
                    wire.client.prune(wire.client.render_tick(0.0));
                }
                let seat = seen.start.as_ref().map(|s| Vec3::from(s.cast[0].at));
                // What the other draws of him, every frame from the call until he leaves
                // the watching (the zone lets him go a round trip before he knows).
                if let (Some(seat), false) = (seat, left) {
                    let shown = other.client.others_at(other.client.render_tick(0.0));
                    if let Some(him) = shown.iter().find(|e| e.id == master.entity) {
                        let far = (him.pos - stood).length().min((him.pos - seat).length());
                        seen.glided = seen.glided.max(far);
                        seen.others_flags |= him.flags;
                    }
                }
                if let (Some(at), Some(seat), false) = (began, seat, left)
                    && at.elapsed() > Duration::from_millis(1200)
                {
                    assert!(master.client.held(), "the own record says he is held");
                    seen.off_seat = Some((master.client.mover.mv.origin - seat).length());
                    left = true;
                    let id = seen.start.as_ref().unwrap().id;
                    control::send(&mut master.send, &FromClient::SceneLeave { id }).await.unwrap();
                }
                if let (Some(at), Some(seat)) = (over, seat)
                    && at.elapsed() > Duration::from_millis(1000)
                {
                    seen.walked = (master.client.mover.mv.origin - seat).length();
                    seen.unexplained = master.client.stats.corrections_unexplained;
                    break;
                }
            }
            dg = master.conn.read_datagram() => {
                let _ = master.client.on_snapshot(bsp.as_ref(), &dg.unwrap());
            }
            dg = other.conn.read_datagram() => {
                let _ = other.client.on_snapshot(bsp.as_ref(), &dg.unwrap());
            }
            msg = master.recv.recv::<FromZone>() => match msg.unwrap() {
                Some(FromZone::Scene(start)) => {
                    // (Where he stands as the scene is called: on the ground by now.)
                    stood = master.client.mover.mv.origin;
                    began = Some(Instant::now());
                    seen.start = Some(start);
                }
                Some(FromZone::SceneEnd { why, .. }) => {
                    over = Some(Instant::now());
                    seen.ended = Some(why);
                }
                Some(FromZone::Gm(gm_net::control::GmNews::Refused(why))) => panic!("refused: {why}"),
                _ => {}
            },
            msg = other.recv.recv::<FromZone>() => {
                if matches!(msg.unwrap(), Some(FromZone::Scene(_) | FromZone::SceneEnd { .. })) {
                    seen.told_other = true;
                }
            }
        }
    }
    zone.abort();
    seen
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_scene_over_the_protocol_holds_its_man_and_tells_nobody_else() {
    // A dungeon's rate and a town's.
    for rate in [TickRate::COMBAT, TickRate::new(20)] {
        let seen = play(rate).await;
        let start = seen.start.as_ref().expect("he is told of the scene");
        println!(
            "{} Hz: off his seat {:?}, the other saw him {:.1} off both places, walked {:.0} after; ended {:?}",
            rate.hz(),
            seen.off_seat,
            seen.glided,
            seen.walked,
            seen.ended
        );
        assert_eq!(start.cast.len(), 1);
        let seat = &start.cast[0];
        // (The other stands beside him, where both came in: a mark a stranger stands on is
        // passed over, so his seat is the first that is free.)
        assert_eq!((seat.part, seat.slot), (Part::Opener, 0));
        assert_ne!(seat.mark, NO_MARK);
        // Held: on his seat to the wire's quarter unit, whatever he pressed.
        assert!(seen.off_seat.unwrap() < 1.0, "{:?}", seen.off_seat);
        // The other: told nothing; saw a held body that was put, and never one on its way.
        assert!(!seen.told_other);
        assert!(seen.others_flags & flags::STAGED != 0 && seen.others_flags & flags::PLACED != 0);
        assert!(
            seen.glided < 1.0,
            "he was drawn {} units off both places",
            seen.glided
        );
        // He left the watching and nobody else watched: over. Then he walks.
        assert_eq!(seen.ended, Some(Ending::AllLeft));
        assert!(seen.walked > 40.0, "{}", seen.walked);
        assert_eq!(seen.unexplained, 0);
    }
}
