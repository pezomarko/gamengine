//! The zone's pace (GM.md 2, `Pace`): a zone at 0.7 steps its ticks 0.7 times as often by the
//! wall, tells every client so when it comes in and when it changes, and remembers it. Bots
//! keep that pace: at 0.7 and over a change of it none of their frames is dropped or late that
//! would not be at 1.0, and a fight comes out the same tick for tick.
//! Everything here runs in simulated time.

mod common;

use std::collections::BTreeMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::time::Duration;

use common::{
    Match, Outcome, client_endpoint, net_budget, network, play_at, summarize, zone_addr, zone_of,
};
use gm_bot::{Behaviour, Brain, View};
use gm_bsp::Bsp;
use gm_core::build::Sheet;
use gm_core::tick::TickRate;
use gm_core::vocab::EntityId;
use gm_net::PROTOCOL_VERSION;
use gm_net::client::ClientState;
use gm_net::control::{self, BuildChoice, FromClient, FromZone, GmNews, GmOp};
use gm_net::transport::SERVER_NAME;
use tokio::time::Instant;

struct Wire {
    /// (Held: the connection lives as long as they do.)
    _endpoint: quinn::Endpoint,
    conn: quinn::Connection,
    send: quinn::SendStream,
    recv: control::Reader,
    /// The zone's tick as he came in, and when that was.
    came: (u32, Instant),
    /// The pace he was told as he came in, his body, and what it wears.
    pace: f32,
    entity: EntityId,
    sheet: Sheet,
}

async fn join(endpoint: quinn::Endpoint, addr: SocketAddr, name: &str) -> Wire {
    join_as(endpoint, addr, name, None).await
}

async fn join_as(
    endpoint: quinn::Endpoint,
    addr: SocketAddr,
    name: &str,
    build: Option<&str>,
) -> Wire {
    let conn = endpoint.connect(addr, SERVER_NAME).unwrap().await.unwrap();
    let (mut send, recv) = conn.open_bi().await.unwrap();
    let mut recv = control::Reader::new(recv);
    let hello = FromClient::Hello {
        version: PROTOCOL_VERSION as u16,
        name: name.into(),
        token: Vec::new(),
        build: build.map(|b| BuildChoice::Preset(b.into())),
        team: 0,
    };
    control::send(&mut send, &hello).await.unwrap();
    let Some(FromZone::Welcome {
        server_tick,
        entity,
        ..
    }) = recv.recv().await.unwrap()
    else {
        panic!("no welcome");
    };
    let came = (server_tick, Instant::now());
    let Some(FromZone::Content {
        pace,
        pack,
        own,
        team,
        worn,
        ..
    }) = recv.recv().await.unwrap()
    else {
        panic!("no content");
    };
    Wire {
        _endpoint: endpoint,
        conn,
        send,
        recv,
        came,
        pace,
        entity,
        sheet: Sheet::wearing(own, worn, &pack, team),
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

    /// Whatever the zone says up to then, or until it ends.
    async fn hears_until(&mut self, at: Instant) {
        let words = async { while let Ok(Some(_)) = self.recv.recv::<FromZone>().await {} };
        let _ = tokio::time::timeout_at(at, words).await;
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

/// The bots of a fight: blades and frostweavers who look for each other.
fn fight(bots: usize, secs: u64, loss: f64, one_way_ms: (u64, u64)) -> Match {
    Match {
        behaviours: vec![Behaviour::Hunter],
        builds: vec![Some("blade".into()), Some("frostweaver".into())],
        report_every: Duration::from_secs(1),
        ..Match::simple(bots, secs, loss, one_way_ms, 7)
    }
}

/// A place of the test's own for a zone's tuning and its replays.
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("gm-pace-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// The match in a zone that starts at `pace`, its fight recorded in `dir`.
fn played(
    m: Match,
    pace: f32,
    dir: &Path,
    also: impl FnOnce(&mut turmoil::Sim<'static>, &common::ZoneSide),
) -> Outcome {
    let tuning = dir.join("tuning.toml");
    std::fs::write(&tuning, format!("pace = {pace:?}\n")).unwrap();
    let replays = dir.to_path_buf();
    let change = move |_: &mut _, cfg: &mut gm_server::ZoneConfig| {
        cfg.gm_names = vec!["Master".into()];
        cfg.tuning_file = Some(tuning.clone());
        cfg.replay = Some(gm_server::ReplayConfig {
            dir: replays.clone(),
            bytes_per_hour: 1 << 30,
            zone: "pace".into(),
        });
    };
    let o = play_at(m, pace, change, also);
    // Whatever the pace, a frame too many is one the bots should not have sent.
    assert_eq!(
        o.server.dropped_frames,
        0,
        "frames dropped\n{}",
        summarize(&o)
    );
    o
}

/// The zone's ticks a second of the wall, by its own reports that lie wholly between two
/// moments of its run.
fn zone_hz(o: &Outcome, from: f64, to: f64) -> f64 {
    let (mut at, mut last) = (0.0, 0);
    let (mut ticks, mut secs) = (0, 0.0);
    for w in &o.windows {
        if at >= from && at + w.window_secs <= to {
            ticks += w.tick - last;
            secs += w.window_secs;
        }
        (at, last) = (at + w.window_secs, w.tick);
    }
    assert!(secs > 0.0, "no report between {from} and {to} s");
    ticks as f64 / secs
}

/// What every tick of the recorded fight came to: every body as it was seen, and all that
/// happened. (But a reaction's time, which is a person's and so the wall's: ANTICHEAT.md 4.2.)
fn ticks_of(dir: &Path) -> BTreeMap<u32, u64> {
    let mut ticks = BTreeMap::new();
    for file in std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()) {
        if file.extension().is_some_and(|e| e == "gmr") {
            let replay = gm_replay::Replay::read(&std::fs::read(&file).unwrap()).unwrap();
            for f in &replay.frames {
                let mut h = DefaultHasher::new();
                f.snapshot.entities.hash(&mut h);
                f.snapshot.removed.hash(&mut h);
                for e in &f.events {
                    if !matches!(e, gm_replay::Event::Reaction { .. }) {
                        format!("{e:?}").hash(&mut h);
                    }
                }
                ticks.insert(f.tick, h.finish());
            }
        }
    }
    ticks
}

fn hash_of(ticks: &BTreeMap<u32, u64>) -> u64 {
    let mut h = DefaultHasher::new();
    ticks.hash(&mut h);
    h.finish()
}

/// One of gm-bot's hunters by a clock of the test's own, for `ticks` of its ticks. A bot
/// (`run_bot`) thinks for the first time as its `Content` comes, which is as a snapshot comes:
/// which of the two is first is a coin's toss every tick, and two runs of it at 1.0 are two
/// fights. This one thinks two fifths of a tick after its snapshots come, and what it sends is
/// there a third of a tick after one of the zone's: nothing in its run hangs on a toss.
async fn fighter(mut me: Wire, seed: u64, bsp: Arc<Bsp>, ticks: u32) {
    let rate = TickRate::COMBAT;
    let mut client = ClientState::new(me.entity, rate, me.sheet.clone());
    let mut brain = Brain::new(seed, Behaviour::Hunter);
    let period = rate.period().div_f64(me.pace as f64);
    me.conn.read_datagram().await.unwrap();
    let mut next = Instant::now() + period.mul_f64(0.4);
    let mut done = 0;
    while done < ticks {
        tokio::select! {
            _ = tokio::time::sleep_until(next) => {
                next += period;
                done += 1;
                let seen = client.render_tick(0.0);
                let others = client.others_at(seen);
                let input = brain.think(&View {
                    me: &client.mover,
                    kit: &client.sheet.kit,
                    frame: client.sheet.build.frame,
                    team: client.sheet.team,
                    alive: client.own_alive,
                    health: client.own_health,
                    others: &others,
                    tick: client.tick.wrapping_add(1),
                });
                let datagram = client.local_tick(bsp.as_ref(), input);
                me.conn.send_datagram(datagram.encode().into()).unwrap();
                client.prune(seen);
            }
            dg = me.conn.read_datagram() => {
                client.on_snapshot(bsp.as_ref(), &dg.unwrap()).unwrap();
            }
            msg = me.recv.recv::<FromZone>() => assert!(msg.unwrap().is_some()),
        }
    }
}

/// The simulation does not know the pace. The line is one on which everything takes as many
/// ticks of the zone at either (7 ms, and 10 at 0.7), so nothing but the pace differs.
#[test]
fn a_fight_at_0_7_is_the_same_tick_for_tick() {
    let run = |name: &str, pace: f32, one_way: u64| {
        let dir = scratch(name);
        let people = |sim: &mut turmoil::Sim<'static>, side: &common::ZoneSide| {
            let addr = zone_addr(sim);
            for i in 0..6u32 {
                let (cert, bsp) = (side.cert.clone(), side.bsp.clone());
                sim.client(format!("fighter{i}"), async move {
                    let comes = Duration::from_millis(250 * i as u64);
                    tokio::time::sleep(comes.div_f64(pace as f64)).await;
                    let endpoint = client_endpoint(cert, 0.0, i as u64).await?;
                    let build = ["blade", "frostweaver"][i as usize % 2];
                    let me = join_as(endpoint, addr, &format!("Fighter{i}"), Some(build)).await;
                    assert_eq!(me.pace, pace);
                    fighter(me, 7000 + i as u64, bsp, 20 * 64).await;
                    Ok(())
                });
            }
        };
        let o = played(fight(0, 22, 0.0, (one_way, one_way)), pace, &dir, people);
        let hz = zone_hz(&o, 1.0, 20.0);
        let ticks = ticks_of(&dir);
        let _ = std::fs::remove_dir_all(&dir);
        println!(
            "at {pace}: {hz:.2} ticks a second, {} ticks {:016x}\n{}",
            ticks.len(),
            hash_of(&ticks),
            summarize(&o)
        );
        (o, hz, ticks)
    };
    let (one, hz, as_authored) = run("one", 1.0, 7);
    assert!((hz / 64.0 - 1.0).abs() < 0.02, "{hz} ticks a second at 1.0");
    let (slow, hz, slowed) = run("slow", 0.7, 10);
    assert!((hz / 44.8 - 1.0).abs() < 0.02, "{hz} ticks a second at 0.7");

    for (o, pace) in [(&one, 1.0), (&slow, 0.7)] {
        assert_eq!(o.server.joins, 6, "at {pace}");
        assert!(o.server.kills > 0, "nobody won at {pace}");
    }
    assert_eq!(slow.server.starved_ticks, one.server.starved_ticks);
    assert!(as_authored.len() > 15 * 64, "{} ticks", as_authored.len());
    let differs = as_authored.iter().find(|(t, h)| slowed.get(t) != Some(h));
    assert_eq!(
        differs, None,
        "the first tick that came out otherwise at 0.7"
    );
    assert_eq!(hash_of(&as_authored), hash_of(&slowed));
}

/// The bots of the runs below.
const BOTS: usize = 8;

/// A good line, and netcode.rs's: 150 ms there and back, 3% lost each way.
fn lines() -> [(&'static str, f64, (u64, u64)); 2] {
    [
        ("good", 0.0, (5, 6)),
        ("bad", net_budget("test_loss"), (65, 85)),
    ]
}

/// The ticks of the zone that found no frame of a bot's to run, one having come late or been
/// lost; `idle` are those of a game master, who sends none. On a bad line how many is the
/// wire's luck: with twelve seeds 134 to 281 of a run's 10,000 or so at 1.0 and 103 to 185 at
/// 0.7; 150 to 353 of 12,000 without a change of the pace and 205 to 285 over one
/// (2026-12-27). It is held to 5% there.
fn late(what: &str, o: &Outcome, idle: u64) -> u64 {
    let (r, text) = (&o.server, summarize(o));
    let (late, sent) = (
        r.starved_ticks - idle,
        o.bots.iter().map(|b| b.ticks as u64).sum::<u64>(),
    );
    println!(
        "{what}: {late} late, {} dropped, {} run of {sent} sent\n{text}",
        r.dropped_frames, r.executed_frames
    );
    assert_eq!(o.bots.len(), BOTS, "{what}");
    assert!(r.kills > 0, "{what}: nobody fought");
    if o.wire_lost > 0 {
        assert!(late * 20 < sent, "{what}: {late} late of {sent}");
    } else {
        // (The last two of a bot were on their way, or in the zone's reserve, as it left.)
        assert!(
            sent - r.executed_frames <= 3 * BOTS as u64,
            "{what}: frames lost"
        );
    }
    late
}

#[test]
fn bots_keep_the_pace_of_a_zone_at_0_7() {
    for (line, loss, one_way) in lines() {
        let [one, slow] = [1.0f32, 0.7].map(|pace| {
            let dir = scratch(&format!("{line}-{pace}"));
            let o = played(fight(BOTS, 20, loss, one_way), pace, &dir, |_, _| {});
            let _ = std::fs::remove_dir_all(&dir);
            let hz = zone_hz(&o, 1.0, 20.0);
            assert!(
                (hz / (64.0 * pace as f64) - 1.0).abs() < 0.02,
                "{hz} at {pace}"
            );
            late(&format!("{line} line at {pace}, {hz:.2} Hz"), &o, 0)
        });
        assert!(
            loss > 0.0 || slow <= one,
            "{slow} late at 0.7, {one} at 1.0"
        );
    }
}

/// The bots in a zone that starts at 1.0, is asked for `slower` at 8 s and for 1.0 again at
/// 16 s: how many of their frames were late.
fn changed(line: &str, loss: f64, one_way: (u64, u64), slower: f32) -> u64 {
    let dir = scratch(&format!("{line}-changed-{slower}"));
    let came = Arc::new(AtomicU32::new(0));
    let here = came.clone();
    let o = played(
        fight(BOTS, 24, loss, one_way),
        1.0,
        &dir,
        move |sim, side| {
            let (addr, cert) = (zone_addr(sim), side.cert.clone());
            sim.client("master", async move {
                let start = Instant::now();
                let endpoint = client_endpoint(cert, 0.0, 1).await?;
                let mut master = join(endpoint, addr, "Master").await;
                here.store(master.came.0, Relaxed);
                for (at, pace) in [(8, slower), (16, 1.0)] {
                    master.hears_until(start + Duration::from_secs(at)).await;
                    master.ask(GmOp::Pace(pace)).await;
                    assert_eq!(master.told().await, pace);
                }
                // (To the zone's end: so it is known how long he stood there.)
                master.hears_until(start + Duration::from_secs(40)).await;
                Ok(())
            });
        },
    );
    let _ = std::fs::remove_dir_all(&dir);
    let slow = 64.0 * slower as f64;
    let hz = [(1.0, 8.0, 64.0), (9.0, 16.0, slow), (17.0, 24.0, 64.0)].map(|(from, to, due)| {
        let hz = zone_hz(&o, from, to);
        assert!(
            (hz / due - 1.0).abs() < 0.02,
            "{hz} from {from} to {to} s, not {due}"
        );
        hz
    });
    let idle = o.server.tick - came.load(Relaxed) as u64;
    late(&format!("{line} line over {slower}, {hz:.2?} Hz"), &o, idle)
}

#[test]
fn bots_keep_a_pace_that_changes_under_a_fight() {
    for (line, loss, one_way) in lines() {
        let [one, slow] = [1.0f32, 0.7].map(|slower| changed(line, loss, one_way, slower));
        // A bot hears of a quicker pace half a trip after the zone has gone over to it, so one
        // frame of its may miss its tick there (of all eight, 0 to 3 did with twelve seeds).
        assert!(
            loss > 0.0 || slow <= one + BOTS as u64,
            "{slow} late over a change, {one} without"
        );
    }
}
