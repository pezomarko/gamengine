//! `E` pressed on the run (SKILLS.md 5): the word for the zone overtakes the steps before it,
//! so a body that its own client has within reach of the shrine is not there yet for the
//! zone. The press counts all the same: it waits for the steps. One made from too far for
//! that is answered at once.

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use bytes::Bytes;
use glam::Vec3;
use gm_bsp::Bsp;
use gm_core::build::Sheet;
use gm_core::sim::Input;
use gm_core::tick::TickRate;
use gm_core::trace::Hull;
use gm_net::PROTOCOL_VERSION;
use gm_net::client::ClientState;
use gm_net::control::{self, FromClient, FromZone, stall_in_reach};
use gm_net::transport::{Identity, SERVER_NAME, client_config, server_config};
use gm_server::{ZoneConfig, ZoneWorld};
use gm_words::{W, w};

const MAP: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../assets/maps/built/test_room.bsp"
);

/// What came of one press: the zone's answer, how long it took, how fast the body ran when
/// it pressed, and how far off its own client had it.
struct Pressed {
    line: String,
    after: Duration,
    speed: f32,
    off: f32,
}

/// One client runs from the spawn at a shrine 320 units ahead of it and presses once: the
/// first frame in which its own body is in reach, or (`early`) that many units before.
async fn press(rate: TickRate, early: f32) -> Pressed {
    let identity = Identity::generate(&["localhost"]).unwrap();
    let mut world = ZoneWorld::load(Path::new(MAP)).unwrap();
    // One way into the room, and the shrine along the way it looks, wherever that is.
    world.spawns.truncate(1);
    let spawn = world.spawns[0];
    let ahead = gm_core::movement::yaw_vectors(spawn.yaw).0;
    let feet = Vec3::Z * Hull::Player.mins().z;
    let shrine = spawn.origin + feet + ahead * 320.0;
    world.shrines = vec![shrine];
    let bsp = Arc::new(Bsp::load(Path::new(MAP)).unwrap());
    let listen = "127.0.0.1:0".parse().unwrap();
    let endpoint = quinn::Endpoint::server(server_config(&identity).unwrap(), listen).unwrap();
    let addr = endpoint.local_addr().unwrap();
    let cfg = ZoneConfig {
        rate,
        ..ZoneConfig::default()
    };
    let zone = tokio::spawn(gm_server::run(
        cfg,
        Arc::new(world),
        endpoint,
        std::future::pending(),
    ));

    let mut endpoint = quinn::Endpoint::client("127.0.0.1:0".parse().unwrap()).unwrap();
    endpoint
        .set_default_client_config(client_config(std::slice::from_ref(&identity.cert)).unwrap());
    let conn = endpoint.connect(addr, SERVER_NAME).unwrap().await.unwrap();
    let (mut send, recv) = conn.open_bi().await.unwrap();
    let mut recv = control::Reader::new(recv);
    let hello = FromClient::Hello {
        version: PROTOCOL_VERSION as u16,
        name: "Runner".into(),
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
    let mut client = ClientState::new(entity, rate, Sheet::new(own, &pack, team));
    let mut next = tokio::time::Instant::now();
    let give_up = Instant::now() + Duration::from_secs(20);
    let mut pressed: Option<(Instant, f32, f32)> = None;
    let out = loop {
        assert!(Instant::now() < give_up, "no answer: {pressed:?}");
        tokio::select! {
            _ = tokio::time::sleep_until(next) => {
                next += rate.period();
                let at = client.mover.mv.origin + feet;
                let off = (shrine - at).truncate().length();
                let near = stall_in_reach(shrine.into(), (at + ahead * early).into());
                if pressed.is_none() && client.synced() && near {
                    control::send(&mut send, &FromClient::Shrine).await.unwrap();
                    pressed = Some((Instant::now(), client.mover.mv.ground_speed(), off));
                }
                let input = Input {
                    yaw: spawn.yaw,
                    forward: if client.synced() { 1.0 } else { 0.0 },
                    ..Input::default()
                };
                let frame = client.local_tick(bsp.as_ref(), input);
                conn.send_datagram(Bytes::from(frame.encode())).unwrap();
                client.prune(client.render_tick(0.0));
            }
            dg = conn.read_datagram() => {
                let _ = client.on_snapshot(bsp.as_ref(), &dg.unwrap());
            }
            msg = recv.recv::<FromZone>() => {
                if let Some(FromZone::ChatFrom { from: 0, text }) = msg.unwrap()
                    && let Some((when, speed, off)) = pressed
                {
                    break Pressed { line: text, after: when.elapsed(), speed, off };
                }
            }
        }
    };
    zone.abort();
    out
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_press_on_the_run_waits_for_the_steps_before_it() {
    // A dungeon's rate and a town's.
    for rate in [TickRate::COMBAT, TickRate::new(20)] {
        let p = press(rate, 0.0).await;
        println!(
            "{} Hz: {:.0} units off at {:.0} u/s: {:?} after {:?}",
            rate.hz(),
            p.off,
            p.speed,
            p.line,
            p.after
        );
        assert!(p.speed > 150.0, "it did not run: {:.0} u/s", p.speed);
        assert!(p.off > 60.0, "it did not press at the edge: {:.0}", p.off);
        assert_eq!(p.line, w(W::SaidShrineCleanText), "at {} Hz", rate.hz());
    }
    // From too far for any step on its way: refused, and at once.
    let p = press(TickRate::COMBAT, 200.0).await;
    println!("{:.0} units off: {:?} after {:?}", p.off, p.line, p.after);
    assert_eq!(p.line, w(W::SaidShrineFarText));
    assert!(p.after < Duration::from_millis(400), "{:?}", p.after);
}
