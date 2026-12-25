//! The tester's fights of sixteen (report T5, the architect's answers of 2026-12-25): each
//! finding's case rebuilt here, through the real client's netcode where it starts there.

use glam::Vec3;
use gm_core::collide::BoxWorld;
use gm_core::sim::{anim, test_content};
use gm_core::tick::TickRate;
use gm_net::bands::band_scheduled;
use gm_net::client::ClientState;
use gm_net::quant;
use gm_net::snapshot::{EntityState, OwnState, Snapshot, SpawnInfo, flags};

use super::cues::Scene;
use super::read_tracks;
use super::synth::Cue;

const OWN: u32 = 1;
const FAR: u32 = 2;

fn record(id: u32, pos: Vec3, stance: u8) -> EntityState {
    EntityState {
        id,
        spawn: SpawnInfo::Player {
            frame: 1,
            team: 2,
            aspects: 1,
        },
        pos: quant::quantize_pos3(pos.to_array()),
        yaw: quant::yaw_to_wire(180.0),
        pitch: quant::pitch_to_wire(0.0),
        vel: (id == OWN).then(|| quant::quantize_vel3([0.0; 3])),
        anim: stance,
        acting: 0,
        health: (id == OWN).then_some(100),
        flags: flags::ALIVE | flags::ON_GROUND,
        status: 0,
    }
}

/// T5's F1 (the architect: a death is heard once, keyed by the death itself; the netcode's
/// part found and proved for its first owner). A body dies 200 units from the client's eye
/// (the near band) and comes back at its spawn 3,000 units off (the far band, listed one tick
/// in six), while this client's acks are late (a slow client: the zone's baseline stays the
/// snapshot of the death). The zone sends the body as its session does (`gm-server`
/// `session.rs`: a body its band does not list this tick is the baseline's record, carried):
/// on its band's ticks the new record at the spawn, on the others the baseline's, dead where
/// it died. The client (`gm-net` `client.rs`, `on_snapshot`) keeps a carried record when its
/// own band schedule "lists" it, and judges that by the carried record's own place, where the
/// body died, in the near band: so it takes every carried record for a new sample, and the
/// body's track goes dead, alive at its spawn, dead again, five times in six. The sound reads
/// each return to `DEAD` from another place as the record carried that it is
/// (`Seen::carried_back`): the death is heard once.
#[test]
fn t5_f1_a_far_body_s_death_is_heard_once() {
    let rate = TickRate::COMBAT;
    let world = BoxWorld::floor();
    let mut c = ClientState::new(OWN, rate, test_content::phase2_sheet(rate));
    let own = EntityState {
        health: Some(100),
        ..record(OWN, Vec3::new(0.0, 0.0, 24.0), anim::IDLE)
    };
    let own_state = OwnState {
        stamina: c.sheet.derived.stamina as u16,
        focus: c.sheet.derived.focus as u16,
        ..OwnState::default()
    };
    let (died_at, spawn) = (Vec3::new(200.0, 0.0, 24.0), Vec3::new(3000.0, 0.0, 24.0));
    let snapshot = |tick: u32, b: EntityState| {
        let mut s = Snapshot::new(tick);
        s.own = own_state.clone();
        s.entities = vec![own, b];
        s
    };
    // The body standing, then dead where it stood: what the client acked last.
    let alive = snapshot(100, record(FAR, died_at, anim::IDLE));
    c.on_snapshot(&world, &alive.encode(None))
        .expect("a snapshot");
    let mut dead = snapshot(101, record(FAR, died_at, anim::DEAD));
    dead.baseline_tick = 100;
    dead.normalize(Some(&alive));
    c.on_snapshot(&world, &dead.encode(Some(&alive)))
        .expect("a snapshot");
    // Back at its spawn from tick 102; the zone's baseline for this client is still 101.
    let mut listed = 0;
    for tick in 102..=161u32 {
        let fresh = band_scheduled(
            rate,
            tick,
            FAR,
            (spawn - Vec3::new(0.0, 0.0, 24.0)).length(),
        );
        listed += fresh as u32;
        let b = if fresh {
            record(FAR, spawn, anim::IDLE)
        } else {
            *dead.find(FAR).expect("in the baseline")
        };
        let mut s = snapshot(tick, b);
        s.baseline_tick = 101;
        s.normalize(Some(&dead));
        c.on_snapshot(&world, &s.encode(Some(&dead)))
            .expect("a snapshot");
    }
    // The netcode's part: the track's returns to `DEAD` after the body came back.
    let samples = &c.tracks()[&FAR].samples;
    let returns = samples
        .iter()
        .zip(samples.iter().skip(1))
        .filter(|(a, b)| a.1.anim != anim::DEAD && b.1.anim == anim::DEAD)
        .count();
    let stale_dead = samples
        .iter()
        .filter(|(t, e)| *t > 101 && e.anim == anim::DEAD)
        .count();
    println!(
        "F1: of 60 ticks after the body came back, its band listed it on {listed}; the client's \
         track holds {} samples, {stale_dead} of them dead where it died after it came back, \
         {returns} returns to `DEAD`",
        samples.len()
    );
    assert!(
        returns > 1 && stale_dead > 0,
        "the netcode keeps carried records for new samples"
    );
    // The sound: every frame's render tick a tick on.
    let mut s = Scene::new(rate.dt());
    let mut deaths = 0;
    for t in 100..=165u32 {
        read_tracks(&mut s, c.tracks(), t, &|_, _| false);
        deaths += s
            .take(Vec3::ZERO)
            .iter()
            .filter(|h| h.cue == Cue::Death)
            .count();
    }
    println!(
        "F1: the sound heard {deaths} death, and did not read {} carried samples",
        s.carried
    );
    assert_eq!(deaths, 1, "a death is heard once");
}
