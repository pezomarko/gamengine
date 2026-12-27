//! The zone's pace (GM.md 2, `Pace`): a zone at 0.7 steps its ticks 0.7 times as often by the
//! wall, tells every client so when it comes in and when it changes, and remembers it.
//! Everything here runs in simulated time.

mod common;

use std::time::Duration;

use common::{Match, client_endpoint, network, zone_addr, zone_of};
use gm_net::PROTOCOL_VERSION;
use gm_net::control::{self, FromClient, FromZone, GmNews, GmOp};
use gm_net::transport::SERVER_NAME;
use tokio::time::Instant;

struct Wire {
    /// (Held: the connection lives as long as they do.)
    _endpoint: quinn::Endpoint,
    _conn: quinn::Connection,
    send: quinn::SendStream,
    recv: control::Reader,
    /// The zone's tick as he came in, and when that was.
    came: (u32, Instant),
    /// The pace he was told as he came in.
    pace: f32,
}

async fn join(endpoint: quinn::Endpoint, addr: std::net::SocketAddr, name: &str) -> Wire {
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
    let Some(FromZone::Welcome { server_tick, .. }) = recv.recv().await.unwrap() else {
        panic!("no welcome");
    };
    let came = (server_tick, Instant::now());
    let Some(FromZone::Content { pace, .. }) = recv.recv().await.unwrap() else {
        panic!("no content");
    };
    Wire {
        _endpoint: endpoint,
        _conn: conn,
        send,
        recv,
        came,
        pace,
    }
}

impl Wire {
    async fn ask(&mut self, op: GmOp) {
        control::send(&mut self.send, &FromClient::Gm(op))
            .await
            .unwrap();
    }

    /// The pace of the next `Content`.
    async fn told(&mut self) -> f32 {
        loop {
            if let FromZone::Content { pace, .. } = self.recv.recv().await.unwrap().unwrap() {
                return pace;
            }
        }
    }

    /// The next word to a game master.
    async fn news(&mut self) -> GmNews {
        loop {
            match self.recv.recv().await.unwrap().unwrap() {
                FromZone::Gm(GmNews::Granted) => {}
                FromZone::Gm(news) => return news,
                _ => {}
            }
        }
    }
}

/// The zone's ticks a second of the wall between two arrivals.
fn hz(a: &Wire, b: &Wire) -> f64 {
    (b.came.0 - a.came.0) as f64 / (b.came.1 - a.came.1).as_secs_f64()
}

/// A match nobody plays: its zone, whose tuning is kept in a file of the test's own.
fn quiet(secs: u64) -> Match {
    Match::simple(0, secs, 0.0, (5, 6), 3)
}

#[test]
fn whoever_comes_in_and_whoever_is_in_is_told_the_pace() {
    let m = quiet(60);
    let mut sim = network(&m);
    let file = std::env::temp_dir().join(format!("gm-pace-live-{}.toml", std::process::id()));
    let kept = file.clone();
    let side = zone_of(&mut sim, &m, move |_, cfg| {
        cfg.gm_names = vec!["Master".into()];
        cfg.tuning_file = Some(kept.clone());
    });
    let (addr, cert, kept) = (zone_addr(&sim), side.cert.clone(), file.clone());
    sim.client("people", async move {
        let on = async |seed| client_endpoint(cert.clone(), 0.0, seed).await.unwrap();
        let mut master = join(on(1).await, addr, "Master").await;
        let mut other = join(on(2).await, addr, "Other").await;
        assert_eq!((master.pace, other.pace), (1.0, 1.0));
        tokio::time::sleep(Duration::from_secs(10)).await;
        let third = join(on(3).await, addr, "Third").await;
        let was = hz(&other, &third);
        assert!((was - 64.0).abs() < 0.5, "{was} Hz at 1.0");

        // Those already in are told, the game master what stands besides.
        master.ask(GmOp::Pace(0.7)).await;
        assert_eq!((master.told().await, other.told().await), (0.7, 0.7));
        assert!(matches!(master.news().await, GmNews::Tuning(t) if t.pace == 0.7));
        assert_eq!(gm_content::tuning::read(&kept).unwrap().pace, 0.7);
        let fourth = join(on(4).await, addr, "Fourth").await;
        assert_eq!(fourth.pace, 0.7, "whoever comes in is told too");
        tokio::time::sleep(Duration::from_secs(10)).await;
        let fifth = join(on(5).await, addr, "Fifth").await;
        let is = hz(&fourth, &fifth);
        assert!((is - 44.8).abs() < 0.5, "{is} Hz at 0.7");

        // A reset of the numbers is none of the pace, and a pace out of range is refused.
        master.ask(GmOp::ResetTuning).await;
        assert!(matches!(master.news().await, GmNews::Tuning(t) if t.pace == 0.7));
        master.ask(GmOp::Pace(3.0)).await;
        assert!(matches!(master.news().await, GmNews::Refused(_)));
        assert_eq!(other.told().await, 0.7, "(the reset's)");
        master.ask(GmOp::Pace(1.0)).await;
        assert_eq!(other.told().await, 1.0);
        Ok(())
    });
    sim.run().expect("simulation completes");
    let _ = std::fs::remove_file(&file);
}

#[test]
fn a_zone_starts_at_the_pace_of_its_file() {
    let m = quiet(20);
    let mut sim = network(&m);
    let file = std::env::temp_dir().join(format!("gm-pace-file-{}.toml", std::process::id()));
    std::fs::write(&file, "pace = 0.7\n").unwrap();
    let kept = file.clone();
    let side = zone_of(&mut sim, &m, move |_, cfg| {
        cfg.tuning_file = Some(kept.clone());
    });
    let (addr, cert) = (zone_addr(&sim), side.cert.clone());
    sim.client("people", async move {
        let on = async |seed| client_endpoint(cert.clone(), 0.0, seed).await.unwrap();
        let first = join(on(1).await, addr, "First").await;
        assert_eq!(first.pace, 0.7);
        tokio::time::sleep(Duration::from_secs(10)).await;
        let second = join(on(2).await, addr, "Second").await;
        let is = hz(&first, &second);
        assert!((is - 44.8).abs() < 0.5, "{is} Hz at 0.7");
        Ok(())
    });
    sim.run().expect("simulation completes");
    let _ = std::fs::remove_file(&file);
}
