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
        read_tracks(&mut s, c.tracks(), (t, c.newest_tick), &|_, _| false);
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

mod m3 {
    use glam::Vec3;
    use gm_core::sim::{anim, test_content};
    use gm_core::tick::TickRate;

    use crate::sound::cues::{Kind, Rule, Sample, Scene};
    use crate::sound::sets::Book;
    use crate::sound::synth::Cue;

    fn id(key: &str) -> u16 {
        test_content::pack(TickRate::COMBAT)
            .find(key)
            .expect("in the test pack")
            + 1
    }

    fn body(sid: u32, tick: u32, pos: Vec3, stance: u8, acting: u16) -> Sample {
        Sample {
            id: sid,
            kind: Kind::Body,
            tick,
            pos,
            anim: stance,
            on_ground: true,
            owner: 0,
            harmful: false,
            dir: Vec3::ZERO,
            shot: 0,
            acting: if anim::acts(stance) { acting } else { 0 },
            def: 0,
            status: 0,
            radius: 0.0,
            acted: 0,
        }
    }

    fn thing(sid: u32, tick: u32, owner: u32, def: u32, pos: Vec3, dir: Vec3) -> Sample {
        Sample {
            kind: if dir == Vec3::ZERO {
                Kind::Area
            } else {
                Kind::Projectile
            },
            owner,
            harmful: true,
            dir,
            def,
            radius: if dir == Vec3::ZERO { 96.0 } else { 0.0 },
            ..body(sid, tick, pos, 0, 0)
        }
    }

    /// What the frame's things made of a bolt's end and of an area: rule, patch, pitch.
    fn heard(s: &mut Scene) -> Vec<(Rule, Cue, f32)> {
        s.take(Vec3::ZERO)
            .iter()
            .filter(|h| matches!(h.rule, Rule::AreaMade | Rule::BoltGone))
            .map(|h| (h.rule, h.cue, h.pitch))
            .collect()
    }

    /// T5's M3 (the architect: M3 is finished; 6 of 30 and 8 of 34 Fireball bursts were still
    /// heard as a Firebolt's impact on the cured tip). The zone's record of the tester's fight
    /// A, Lea at ticks 1,759 to 1,818: her Fireball cast and let go (its bolt, her kit's slot
    /// 3, heard let go as a Fireball), Quickening, then a Firebolt cast; her Fireball bursts on
    /// tick 1,809 while she casts the Firebolt. The bolt's end is read four ticks after its
    /// area (the zone lists a thing gone only against the snapshot this client acked last,
    /// and again on every snapshot until a newer one is acked): the area found no bolt gone,
    /// and was heard by what she acted on its tick, the Firebolt (`fire_impact` 1.25). And
    /// Ana's at tick 7,052: a Fireball first seen in flight, 150 ticks after she let it go,
    /// while she casts a Firebolt: its end and its area were both a Firebolt's.
    #[test]
    fn t5_m3_a_fireball_s_burst_is_the_fireball_s_while_a_firebolt_is_cast() {
        let (firebolt, fireball, haste) = (id("firebolt"), id("fireball"), id("haste"));
        let mut s = Scene::new(TickRate::COMBAT.dt());
        s.book = Book::shipped(Some(&test_content::pack(TickRate::COMBAT)));
        let her = Vec3::new(300.0, 100.0, 24.0);
        let stance = |k: u32| match k {
            1759..1785 => (anim::CAST, fireball),
            1803 => (anim::CAST, haste),
            1805..1818 => (anim::CAST, firebolt),
            _ => (anim::IDLE, 0),
        };
        let burst = Vec3::new(-200.0, -300.0, 51.0);
        let from = her + Vec3::new(16.0, 0.0, 22.0);
        let dir = (burst - from).normalize();
        let mut areas = Vec::new();
        for k in 1750..=1820u32 {
            let (st, acting) = stance(k);
            s.sample(body(4, k, her, st, acting));
            if (1785..1809).contains(&k) {
                let flown = (burst - from).length() * (k - 1785) as f32 / 24.0;
                s.sample(thing(201, k, 4, 3, from + dir * flown, dir));
            }
            if k == 1809 {
                s.sample(thing(203, k, 4, 0, burst, Vec3::ZERO));
            }
            if k == 1813 {
                s.removed(201, &|_, _| false);
            }
            areas.extend(heard(&mut s));
        }
        assert_eq!(
            areas,
            [
                (Rule::AreaMade, Cue::FireImpact, 0.8),
                (Rule::AreaMade, Cue::Burst, 1.0)
            ],
            "Lea's burst, by the Fireball's set"
        );
        // Ana's: a Fireball let go in sight teaches her slot 3; the next one is first seen in
        // flight, far from her, while she casts a Firebolt.
        let ana = Vec3::new(-400.0, 400.0, 24.0);
        let mut ends = Vec::new();
        for k in 2000..=2400u32 {
            let (st, acting) = match k {
                2000..2026 => (anim::CAST, fireball),
                2200..2226 => (anim::CAST, fireball),
                2380..2393 => (anim::CAST, firebolt),
                _ => (anim::IDLE, 0),
            };
            s.sample(body(1, k, ana, st, acting));
            if k == 2026 {
                let at = ana + Vec3::new(16.0, 0.0, 22.0);
                s.sample(thing(700, k, 1, 3, at, Vec3::X));
            }
            if k == 2030 {
                s.removed(700, &|_, _| false);
            }
            if (2385..2390).contains(&k) {
                let at = Vec3::new(500.0, -500.0, 50.0) + Vec3::X * (k - 2385) as f32 * 20.0;
                s.sample(thing(785, k, 1, 3, at, Vec3::X));
            }
            if k == 2390 {
                s.removed(785, &|_, _| false);
                s.sample(thing(
                    803,
                    k,
                    1,
                    0,
                    Vec3::new(590.0, -500.0, 50.0),
                    Vec3::ZERO,
                ));
            }
            if k >= 2385 {
                ends.extend(heard(&mut s));
            } else {
                heard(&mut s);
            }
        }
        assert_eq!(
            ends,
            [
                (Rule::AreaMade, Cue::FireImpact, 0.8),
                (Rule::AreaMade, Cue::Burst, 1.0)
            ],
            "Ana's burst seen late: no Firebolt's end, the Fireball's burst"
        );
    }
}

/// T5's AREA (the architect's answer 5; FEEL.md 9's open item 2): an area's sound comes on the
/// frame its ring is drawn. The client draws an entity from its first sample as it comes,
/// before the render tick reaches it (`ClientState::others_at`); the sound read an area at the
/// render tick, a render delay later (4 frames, 110 ms, in the tester's fight). Through the
/// real client, a snapshot a tick, the render tick eight ticks behind: the frame the area is
/// first drawn is the frame its `release` starts.
#[test]
fn t5_area_an_area_is_heard_on_the_frame_its_ring_is_drawn() {
    use super::cues::Rule;
    use super::sets::Book;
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
    let caster = record(FAR, Vec3::new(300.0, 0.0, 24.0), anim::IDLE);
    let area = EntityState {
        id: 50,
        spawn: SpawnInfo::Area {
            owner: FAR,
            def: 1,
            radius: 128,
            harmful: true,
            ability: 0,
        },
        anim: 0,
        health: None,
        flags: 0,
        vel: None,
        ..record(50, Vec3::new(400.0, 50.0, 0.0), 0)
    };
    let mut s = Scene::new(rate.dt());
    s.book = Book::shipped(Some(&test_content::pack(rate)));
    let (mut drawn, mut heard) = (None, None);
    for tick in 100..=150u32 {
        let mut snap = Snapshot::new(tick);
        snap.own = own_state.clone();
        snap.entities = if tick >= 120 {
            vec![own, caster, area]
        } else {
            vec![own, caster]
        };
        snap.normalize(None);
        c.on_snapshot(&world, &snap.encode(None))
            .expect("a snapshot");
        let t = tick - 8;
        if drawn.is_none() && c.others_at(t).iter().any(|e| e.id == 50) {
            drawn = Some(tick);
        }
        read_tracks(&mut s, c.tracks(), (t, c.newest_tick), &|_, _| false);
        if heard.is_none() && s.take(Vec3::ZERO).iter().any(|h| h.rule == Rule::AreaMade) {
            heard = Some(tick);
        }
    }
    println!("AREA: drawn on frame {drawn:?}, heard on frame {heard:?}");
    assert_eq!(drawn, Some(120), "drawn as it comes");
    assert_eq!(heard, drawn, "heard on the frame it is drawn");
}

/// T5's CAP (the architect's answer 6): the cues the cap of eight cuts are counted in the
/// trace and the report, and a screen's click takes a place in the frame's eight, not a
/// ninth. Ten bodies die in one frame while a screen's button is clicked: the click and the
/// seven nearest deaths start, three deaths are cut, each a `cut` line of the trace.
#[test]
fn t5_cap_the_cut_is_counted_and_a_click_is_no_ninth() {
    use std::collections::{BTreeMap, VecDeque};

    use gm_net::client::Track;

    use super::{Listener, Sound};

    let dir = std::env::temp_dir().join(format!("gm-t5-cap-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let (wav, trace) = (dir.join("cap.wav"), dir.join("cap.tsv"));
    let mut sound = Sound::new(70, true, Some(wav));
    sound.trace_into(&trace).unwrap();
    sound.set_rate(TickRate::COMBAT.dt());
    let mut tracks: BTreeMap<u32, Track> = BTreeMap::new();
    for i in 0..10u32 {
        let at = Vec3::new(100.0 + 30.0 * i as f32, 0.0, 24.0);
        let mut samples = VecDeque::new();
        samples.push_back((1, record(10 + i, at, anim::IDLE)));
        samples.push_back((2, record(10 + i, at, anim::DEAD)));
        tracks.insert(
            10 + i,
            Track {
                samples,
                seen: 2,
                removed_at: None,
            },
        );
    }
    let listener = Listener {
        pos: Vec3::new(0.0, 0.0, 46.0),
        yaw: 0.0,
    };
    let world = |_: Vec3, _: Vec3| false;
    sound.frame_begins(0, 0.0);
    sound.feed(&tracks, (1, 1), &world);
    sound.end_frame(1.0 / 60.0, listener);
    sound.frame_begins(1, 1.0 / 60.0);
    sound.play(Cue::Click);
    sound.feed(&tracks, (2, 2), &world);
    sound.end_frame(1.0 / 60.0, listener);
    let report = sound.report();
    sound.finish().unwrap();
    let text = std::fs::read_to_string(&trace).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    let rules: Vec<&str> = text
        .lines()
        .skip(1)
        .map(|l| l.split('\t').nth(4).unwrap())
        .collect();
    let count = |r: &str| rules.iter().filter(|x| **x == r).count();
    println!("CAP: {rules:?}; {report}");
    assert_eq!(count("screen"), 1, "the click");
    assert_eq!(count("stance"), 7, "the seven nearest deaths");
    assert_eq!(count("cut"), 3, "three cut, each in the trace");
    assert!(report.contains(" capped=3"), "{report}");
}
