//! Phase 2 acceptance (PLAN.md 11.8, PROTOCOL.md 9): 16 bots on one zone under turmoil with
//! 150 ms round trip (75 ± 10 ms per hop) and 3% independent datagram loss per direction.
//! Everything here runs in simulated time; a 30-second match takes a few wall-clock seconds.

mod common;

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use common::{Match, client_endpoint, net_budget, network, play, summarize, zone, zone_addr};
use gm_bot::Behaviour;
use gm_net::PROTOCOL_VERSION;
use gm_net::control::{self, FromClient, FromZone};
use gm_net::transport::SERVER_NAME;

/// The most snapshots a client may miss in a row (94 ms of them, what the interpolation
/// delay covers). How many the wire takes in a row is its luck and not the game's doing: with
/// 3% lost and 1% overtaken, five in one run of this test in 1,000, six in one of 27,000 and
/// seven in one of some 700,000. The bar was four until 2026-12-24, and 2 of 556 runs went over
/// it by luck (PROTOCOL.md 9).
const MAX_GAP: u32 = 6;

#[test]
fn sixteen_players_at_150ms_and_3_percent_loss() {
    let secs = 30;
    let o = play(Match {
        behaviours: vec![Behaviour::Wander, Behaviour::Wander, Behaviour::Hunter],
        // Blades and frostweavers (MATRIX.md v2: a blade has no bolt): melee and projectiles both.
        builds: vec![Some("blade".into()), Some("frostweaver".into())],
        ..Match::simple(16, secs, net_budget("test_loss"), (65, 85), 7)
    });
    let text = summarize(&o);
    println!("{text}");
    assert_eq!(o.bots.len(), 16, "every bot finished");
    assert_eq!(o.server.joins, 16);

    // 5. Bandwidth, both directions, QUIC's own UDP byte counters.
    let budget = net_budget("max_bytes_per_player_s");
    for b in &o.bots {
        assert!(
            b.rx_bytes_per_s() < budget,
            "{}: {} B/s down",
            b.name,
            b.rx_bytes_per_s()
        );
        assert!(
            b.tx_bytes_per_s() < budget,
            "{}: {} B/s up",
            b.name,
            b.tx_bytes_per_s()
        );
    }
    assert!(o.server.max_tx_bytes_per_player_s < budget, "{text}");
    assert!(o.server.max_rx_bytes_per_player_s < budget, "{text}");

    // Basic liveness: snapshots flowed at roughly the tick rate, inputs ran.
    for b in &o.bots {
        let expected = (b.secs * 64.0) as u64;
        assert!(
            b.client.snapshots as f64 > expected as f64 * 0.9,
            "{}: {} snapshots in {:.1} s",
            b.name,
            b.client.snapshots,
            b.secs
        );
        assert_eq!(b.client.decode_errors, 0, "{}", b.name);
        assert_eq!(b.client.unknown_baseline, 0, "{}", b.name);
        assert!(
            b.others_seen_max >= 10,
            "{}: saw only {} others",
            b.name,
            b.others_seen_max
        );
    }
    let total_ticks: f64 = o.bots.iter().map(|b| b.ticks as f64).sum();
    assert!(
        o.server.executed_frames as f64 > total_ticks * 0.99,
        "frames executed {} of {} sent",
        o.server.executed_frames,
        total_ticks
    );

    // 2. Input starvation under 1% of ticks per bot on average.
    let server_ticks_with_players = o.server.tick as f64 * 16.0;
    assert!(
        (o.server.starved_ticks as f64) < server_ticks_with_players * 0.01 + 16.0 * 128.0,
        "starved {} of {}",
        o.server.starved_ticks,
        server_ticks_with_players
    );

    // 3. Snapshots: the wire may lose them, the game may not. Every one the zone built left it,
    // and every one that reached a client was used: shown, or late, a newer one having come.
    // (But for the last of a session, built as its bot hung up, and the few that came then.)
    let r = &o.server;
    let kept = r.snapshots_built - r.snapshots_left - r.send_failures;
    assert!(kept <= r.joins, "{kept} never left the zone\n{text}");
    for b in &o.bots {
        let used = b.client.snapshots + b.client.stale_snapshots;
        assert!(
            b.snapshots_arrived - used <= 4,
            "{}: {} snapshots arrived, {used} used",
            b.name,
            b.snapshots_arrived
        );
        assert!(
            b.client.max_gap <= MAX_GAP,
            "{}: max gap {}\n{text}",
            b.name,
            b.client.max_gap
        );
    }
    // (And the wire was as bad as it was asked to be.)
    let lost = o.wire_lost as f64 / o.wire_sent as f64;
    assert!((0.02..0.04).contains(&lost), "the wire lost {lost:.3}");

    // 1. Unexplained corrections (not a hit, death, respawn or body-block): fewer than one per
    // 10 s of movement per bot.
    for b in &o.bots {
        let allowed = (b.secs / 10.0).ceil() as u64;
        assert!(
            b.client.corrections_unexplained <= allowed,
            "{}: {} unexplained of {} corrections (max {:.1} u) in {:.0} s",
            b.name,
            b.client.corrections_unexplained,
            b.client.corrections,
            b.client.max_correction,
            b.secs
        );
    }

    // 4. Combat registers under latency: melee with lag compensation and projectiles both hit.
    assert!(o.server.hits_melee > 0, "no melee hits\n{text}");
    assert!(o.server.hits_projectile > 0, "no projectile hits\n{text}");
    assert_eq!(
        o.server.oversize_drops, 0,
        "snapshots exceeded the datagram budget"
    );
}

#[test]
fn two_players_perfect_network_agree_exactly() {
    let o = play(Match::simple(2, 8, 0.0, (5, 5), 3));
    let text = summarize(&o);
    println!("{text}");
    assert_eq!(o.bots.len(), 2);
    for b in &o.bots {
        assert_eq!(b.client.gaps, 0, "{}", b.name);
        assert_eq!(
            b.client.corrections_unexplained, 0,
            "{}: {} unexplained of {} corrections",
            b.name, b.client.corrections_unexplained, b.client.corrections
        );
        assert!(b.client.snapshots > 8 * 64 - 64, "{}", b.name);
    }
}

/// What one listener heard of the zone's messages.
#[derive(Debug, Default)]
struct Ear {
    name: String,
    /// The pack's bytes on the stream: ten packets.
    content: usize,
    names: BTreeSet<String>,
    snapshots: u64,
    /// Why it hears no more.
    deaf: Option<String>,
}

/// PROTOCOL.md 1: the reliable stream is reliable on a bad line too. Players join one after
/// another at 150 ms and 3% loss, and each reads as the client's network task does from the
/// `Welcome` on (`gm-client/src/net/native.rs`): the snapshots and the messages raced in one
/// `select!`. A message that lost a packet waits a round trip for it, with ten snapshots in
/// between; each player still hears the pack, the roster and everybody who joins after it.
#[test]
fn every_word_of_the_zone_is_heard_on_a_bad_line() {
    const PLAYERS: usize = 24;
    const EVERY: Duration = Duration::from_millis(250);
    let secs = 10;
    let m = Match::simple(PLAYERS, secs, net_budget("test_loss"), (65, 85), 7);
    let mut sim = network(&m);
    let side = zone(&mut sim, &m);
    let addr = zone_addr(&sim);
    let ears: Arc<Mutex<Vec<Ear>>> = Arc::default();
    for i in 0..PLAYERS {
        let (cert, ears, loss) = (side.cert.clone(), ears.clone(), m.loss);
        let name = format!("ear{i:02}");
        sim.client(name.clone(), async move {
            let hang_up = tokio::time::Instant::now() + Duration::from_secs(secs);
            tokio::time::sleep(EVERY * i as u32).await;
            let endpoint = client_endpoint(cert, loss, 9000 + 2 * i as u64).await?;
            let conn = endpoint.connect(addr, SERVER_NAME)?.await?;
            let (mut send, mut recv) = conn.open_bi().await?;
            let hello = FromClient::Hello {
                version: PROTOCOL_VERSION as u16,
                name: name.clone(),
                token: Vec::new(),
                build: None,
                team: 0,
            };
            control::send(&mut send, &hello).await?;
            let welcome = control::recv(&mut recv).await?;
            assert!(matches!(welcome, Some(FromZone::Welcome { .. })));
            let mut ear = Ear {
                name,
                ..Ear::default()
            };
            let mut recv = control::Reader::new(recv);
            while ear.deaf.is_none() {
                tokio::select! {
                    dg = conn.read_datagram() => {
                        dg?;
                        ear.snapshots += 1;
                    }
                    msg = recv.recv::<FromZone>() => match msg {
                        Ok(Some(msg)) => ear.hear(msg),
                        other => ear.deaf = Some(format!("{other:?}")),
                    },
                    _ = tokio::time::sleep_until(hang_up) => break,
                }
            }
            ears.lock().unwrap().push(ear);
            conn.close(0u32.into(), b"done");
            tokio::time::sleep(Duration::from_millis(20)).await;
            Ok(())
        });
    }
    sim.run().expect("simulation completes");

    let ears = ears.lock().unwrap();
    for e in ears.iter() {
        println!(
            "{}: the pack {} B, {} names, {} snapshots, {:?}",
            e.name,
            e.content,
            e.names.len(),
            e.snapshots,
            e.deaf
        );
    }
    assert_eq!(ears.len(), PLAYERS);
    let whole = |e: &&Ear| e.deaf.is_none() && e.content > 0 && e.names.len() == PLAYERS;
    let heard = ears.iter().filter(whole).count();
    assert_eq!(heard, PLAYERS, "players who heard every word");
}

impl Ear {
    fn hear(&mut self, msg: FromZone) {
        match msg {
            FromZone::Content { .. } => {
                self.content = control::encode_framed_any(&msg).unwrap().len();
            }
            FromZone::Roster(players) => {
                self.names.extend(players.into_iter().map(|p| p.name));
            }
            FromZone::PlayerInfo { name, .. } => {
                self.names.insert(name);
            }
            _ => {}
        }
    }
}
