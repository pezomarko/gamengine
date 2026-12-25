//! SCN-0's throwaway probe (never merged): how large the `Content` message is with the real pack.
use gm_core::build::Worn;
use gm_net::control::{FromZone, MAX_MESSAGE_BYTES, encode_framed};

#[test]
fn the_content_message_with_the_real_pack() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/content");
    for hz in [20u32, 64] {
        let rate = gm_core::tick::TickRate::new(hz);
        let pack = gm_content::load_dir(&dir, rate).unwrap();
        let own = pack.builds[0].build.clone();
        let msg = FromZone::Content {
            pack: pack.clone(),
            own,
            team: 1,
            props: vec!["sword".into(); 40],
            worn: Worn::NONE,
        };
        let bytes = encode_framed(&msg).unwrap();
        println!(
            "CONTENT at {hz} Hz: {} bytes of {MAX_MESSAGE_BYTES} ({} abilities, {} creatures, {} stages)",
            bytes.len(),
            pack.abilities.len(),
            pack.creatures.len(),
            pack.stages.len()
        );
    }
}
