//! The control stream beside the datagrams, as every loop that plays reads it (PROTOCOL.md 1):
//! both raced in one `tokio::select!`, which drops the read that did not win.

use std::time::Duration;

use bytes::Bytes;
use gm_net::control;
use gm_net::transport::{Identity, SERVER_NAME, client_config, server_config};
use tokio::time::Instant;

/// Messages whose bytes come in pieces, a snapshot in every gap between them: what a lossy
/// line does to any message longer than a packet, and to a short one that shares its packet's
/// end. Every one is heard, whole and in order.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_message_in_pieces_is_heard_whole_beside_the_snapshots() {
    let identity = Identity::generate(&[]).unwrap();
    let zone = quinn::Endpoint::server(
        server_config(&identity).unwrap(),
        "127.0.0.1:0".parse().unwrap(),
    )
    .unwrap();
    let addr = zone.local_addr().unwrap();
    let told: Vec<String> = (0..12).map(|n| format!("{n}").repeat(40 * n + 1)).collect();
    let say = told.clone();
    let served = tokio::spawn(async move {
        let conn = zone.accept().await.unwrap().await.unwrap();
        let (mut send, _recv) = conn.open_bi().await.unwrap();
        for text in &say {
            let bytes = control::encode_framed_any(text).unwrap();
            // Cut inside the length, just after it, and in the middle.
            let mut from = 0;
            for to in [1, 2, 2 + (bytes.len() - 2) / 2, bytes.len()] {
                send.write_all(&bytes[from..to]).await.unwrap();
                from = to;
                for _ in 0..3 {
                    tokio::time::sleep(Duration::from_millis(2)).await;
                    // (Refused once the listener has heard the last word and gone.)
                    let _ = conn.send_datagram(Bytes::from_static(b"snapshot"));
                }
            }
        }
        conn.closed().await;
    });

    let mut client = quinn::Endpoint::client("127.0.0.1:0".parse().unwrap()).unwrap();
    client.set_default_client_config(client_config(std::slice::from_ref(&identity.cert)).unwrap());
    let conn = client.connect(addr, SERVER_NAME).unwrap().await.unwrap();
    let (_send, recv) = conn.accept_bi().await.unwrap();
    let mut recv = control::Reader::new(recv);
    let (mut heard, mut snapshots) = (Vec::new(), 0);
    let until = Instant::now() + Duration::from_secs(10);
    while heard.len() < told.len() {
        tokio::select! {
            dg = conn.read_datagram() => {
                dg.unwrap();
                snapshots += 1;
            }
            msg = recv.recv::<String>() => {
                heard.push(msg.expect("the stream is in step").expect("and open"));
            }
            _ = tokio::time::sleep_until(until) => {
                panic!("{} of {} heard, {snapshots} snapshots", heard.len(), told.len());
            }
        }
    }
    assert_eq!(heard, told);
    assert!(snapshots > told.len(), "{snapshots} snapshots in between");
    conn.close(0u32.into(), b"done");
    served.await.unwrap();
}
