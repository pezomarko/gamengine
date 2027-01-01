//! The first kit heard (AP6a's proof, FEEL.md 9): a scripted scene of the Sorceress's kit
//! through the whole sound, as `fight.rs` is of today's rules: another Sorceress's Firebolt
//! and its end on a body, her Flame Burst catching four bodies (three heard), her Seal, a
//! Fireball of hers cut by a stagger, her parry that meets a blow and one that runs out, a
//! status landing and ending on her; the own Sorceress's Firebolt from its first tick to its
//! drawn end, a Fireball cut, Quickening and its end, a parry run out. Every beat by the
//! bundle's own sets (her rows name them); its WAV is pinned by its hash, and its trace
//! renders it again to the bit, the stopped voices too.

use std::collections::{BTreeMap, VecDeque};

use glam::Vec3;
use gm_core::build::{Build, Sheet};
use gm_core::sim::{Action, anim, test_content};
use gm_core::tick::TickRate;
use gm_core::vocab::Status;
use gm_net::client::Track;
use gm_net::quant;
use gm_net::snapshot::{EntityState, SpawnInfo, flags};

use super::cues::{Blow, OwnCast, OwnNow, Struck};
use super::{Listener, Sound};

const HZ: f32 = 64.0;
const FPS: f32 = 60.0;
const DELAY: f32 = 8.0;
const FRAMES: u64 = 660;

fn id(key: &str) -> u16 {
    test_content::pack(TickRate::COMBAT)
        .find(key)
        .expect("in the test pack")
        + 1
}

fn body(id: u32, pos: Vec3, stance: u8, acting: u16, status: u32) -> EntityState {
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
        vel: None,
        anim: stance,
        acting: if anim::acts(stance) { acting } else { 0 },
        health: Some(100),
        flags: flags::ALIVE | flags::ON_GROUND,
        status,
    }
}

fn thing(id: u32, owner: u32, pos: Vec3, dir: Vec3, area: bool) -> EntityState {
    EntityState {
        id,
        spawn: if area {
            SpawnInfo::Area {
                owner,
                def: 0,
                radius: 128,
                harmful: true,
                ability: 0,
            }
        } else {
            SpawnInfo::Projectile {
                owner,
                def: 0,
                input_tick: 0,
                ability: 0,
            }
        },
        pos: quant::quantize_pos3(pos.to_array()),
        yaw: quant::yaw_to_wire(dir.y.atan2(dir.x).to_degrees()),
        pitch: quant::pitch_to_wire(0.0),
        vel: None,
        anim: 0,
        acting: 0,
        health: None,
        flags: 0,
        status: 0,
    }
}

/// The bodies caught by her areas: the dummy and three beside it.
const CAUGHT: [(u32, f32, f32); 4] = [
    (4, 500.0, 0.0),
    (5, 540.0, 60.0),
    (6, 520.0, -70.0),
    (7, 600.0, 0.0),
];

fn tracks() -> BTreeMap<u32, Track> {
    let (firebolt, flame, seal, fireball) = (
        id("firebolt"),
        id("flame_burst"),
        id("seal_of_silence"),
        id("fireball"),
    );
    let mut t: BTreeMap<u32, Track> = BTreeMap::new();
    let mut put = |tick: u32, e: EntityState| {
        let track = t.entry(e.id).or_insert_with(|| Track {
            samples: VecDeque::new(),
            seen: tick,
            removed_at: None,
        });
        track.samples.push_back((tick, e));
        track.seen = tick;
    };
    let haste = 1u32 << Status::Haste.index();
    let at = Vec3::new(200.0, 200.0, 24.0);
    for k in 0..=420u32 {
        let (stance, acting) = match k {
            40..=52 => (anim::CAST, firebolt),
            100..=112 => (anim::CAST, flame),
            150..=175 => (anim::CAST, seal),
            220..=224 => (anim::CAST, fireball),
            225..=240 => (anim::STAGGER, 0),
            300..=302 => (anim::PARRY, 0),
            340..=380 => (anim::PARRY, 0),
            _ => (anim::IDLE, 0),
        };
        let status = if (260..290).contains(&k) { haste } else { 0 };
        put(k, body(3, at, stance, acting, status));
        for (who, x, y) in CAUGHT {
            put(k, body(who, Vec3::new(x, y, 24.0), anim::IDLE, 0, 0));
        }
    }
    // Her Firebolt, to the dummy, gone beside it.
    let from = Vec3::new(200.0, 200.0, 40.0);
    let to = Vec3::new(500.0, 0.0, 40.0);
    let dir = (to - from).normalize();
    for k in 53..=70u32 {
        let flown = 30.0 + (k - 53) as f32 * 20.0;
        put(
            k,
            thing(
                40,
                3,
                from + dir * flown.min((to - from).length() - 20.0),
                dir,
                false,
            ),
        );
    }
    put(113, thing(50, 3, Vec3::new(500.0, 0.0, 0.0), Vec3::X, true));
    put(176, thing(51, 3, Vec3::new(520.0, 0.0, 0.0), Vec3::X, true));
    for (gone, tick) in [(40, 71), (50, 140), (51, 200)] {
        t.get_mut(&gone).expect("a track").removed_at = Some(tick);
    }
    t
}

/// The own Sorceress's kit: her Firebolt, Flame Burst, Parry, Quickening, Fireball, Seal.
fn her_kit() -> Sheet {
    let pack = test_content::pack(TickRate::COMBAT);
    let find = |key: &str| pack.find(key).expect("in the test pack");
    let build = Build {
        primary: find("firebolt"),
        secondary: find("flame_burst"),
        guard: Some(find("parry")),
        actives: vec![find("haste"), find("fireball"), find("seal_of_silence")],
        ..test_content::phase2_build(&pack)
    };
    Sheet::new(build, &pack, 0)
}

/// The scene heard: the WAV's bytes and the trace's lines.
pub(crate) fn scene() -> (Vec<u8>, String) {
    let dir = std::env::temp_dir().join(format!("gm-kit-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let (wav, trace) = (dir.join("kit.wav"), dir.join("kit.tsv"));
    let mut sound = Sound::new(70, true, Some(wav.clone()));
    sound.trace_into(&trace).unwrap();
    sound.set_rate(1.0 / HZ);
    let pack = test_content::pack(TickRate::COMBAT);
    sound.scene.book = super::sets::Book::shipped(Some(&pack));
    let sheet = her_kit();
    sound.kit(&sheet.kit);
    let slot = |key: &str| {
        let id = pack.find(key).unwrap() + 1;
        sheet
            .kit
            .abilities
            .iter()
            .position(|a| a.id.0 == id)
            .expect("in her kit") as u8
    };
    let (firebolt, fireball, haste) = (slot("firebolt"), slot("fireball"), slot("haste"));
    let tracks = tracks();
    let world = |_: Vec3, _: Vec3| false;
    let listener = Listener {
        pos: Vec3::new(0.0, 0.0, 46.0),
        yaw: 0.0,
    };
    let frame_dt = 1.0 / FPS;
    let fire = |ability: u8| Action::Fire {
        ability,
        step: 0,
        turn: (0.0, 0.0),
        kick: (0.0, 0.0),
        cone_deg: 0.0,
        headshot: 1.0,
        target: 0,
    };
    let silence = 1u32 << Status::Silence.index();
    let (mut cone_said, mut seal_said) = (false, false);
    for frame in 0..FRAMES {
        let now = frame as f32 * frame_dt;
        sound.frame_begins(frame, now as f64);
        let tick = (now * HZ) as u32 + 10;
        // (The whole render tick, as `fight.rs` has it since RAF1's F1.)
        let t = (now * HZ - DELAY).floor() as u32;
        // The own drawn Firebolt ends on the dummy.
        if frame == 430 {
            sound.landed((Vec3::new(480.0, 0.0, 32.0), 700));
        }
        // The zone's words of her cone's blows and her Seal's, on four bodies each, as the zone
        // tells them: on the tick each area is made (its first sample's, 113 and 176), just
        // before that tick's snapshot (stamped the tick before), shown on the first frame whose
        // render tick has reached the stamp (`Told::due`; review RA3: they were stamped with
        // the frame's number, seven ticks after the cone's area).
        for (stamp, said) in [(112, &mut cone_said), (175, &mut seal_said)] {
            if !*said && t >= stamp {
                *said = true;
                for (who, x, y) in CAUGHT {
                    let at = Vec3::new(x, y, 32.0);
                    sound.struck(Struck::Body {
                        id: who,
                        by: 3,
                        at,
                        tick: stamp,
                        blow: Blow::HIT,
                    });
                }
            }
        }
        // (The newest snapshot's tick: the render delay on.)
        sound.feed(&tracks, (t, t + DELAY as u32), &world);
        let mut casts = Vec::new();
        let mut actions: Vec<(u32, Action)> = Vec::new();
        let mut anims: Vec<(u32, u8)> = Vec::new();
        match frame {
            400 => casts.push((tick, OwnCast::Began(firebolt))),
            412 => actions.push((700, fire(firebolt))),
            450 => casts.push((tick, OwnCast::Began(fireball))),
            460 => casts.push((tick, OwnCast::Stopped(fireball))),
            480 => casts.push((tick, OwnCast::Began(haste))),
            500 => actions.push((tick, Action::ParryOpened)),
            501 => anims.push((tick, anim::PARRY)),
            520 => anims.push((tick + 30, anim::PARRY)),
            540 => anims.push((tick + 30, anim::IDLE)),
            560 => casts.push((tick, OwnCast::Refused(slot("seal_of_silence")))),
            _ => {}
        }
        let me = OwnNow {
            id: 1,
            pos: Vec3::new(0.0, 0.0, 24.0),
            on_ground: true,
            travel: 0.0,
            health: 100,
            alive: true,
        };
        sound.own_casts(&casts);
        sound.own(now, me, &anims, &actions);
        let mask = match frame {
            481..600 => 1u32 << Status::Haste.index(),
            _ => 0,
        } | if (550..620).contains(&frame) {
            silence
        } else {
            0
        };
        sound.own_status(mask);
        sound.predicted(tick, None);
        sound.end_frame(frame_dt, listener);
    }
    sound.finish().unwrap();
    let out = (
        std::fs::read(&wav).unwrap(),
        std::fs::read_to_string(&trace).unwrap(),
    );
    let _ = std::fs::remove_dir_all(&dir);
    out
}

fn hash(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        h ^= *b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// FEEL.md 9 (AP6a): her kit's scene sounds as it was pinned: every beat by her sets. Its
/// WAV and trace are kept where `GM_KIT_OUT` says (by hand, to listen and to check).
#[test]
fn the_first_kit_s_scene_sounds_as_pinned() {
    let (wav, trace) = scene();
    if let Ok(dir) = std::env::var("GM_KIT_OUT") {
        let dir = std::path::Path::new(&dir);
        std::fs::create_dir_all(dir).unwrap();
        std::fs::write(dir.join("kit-scene.wav"), &wav).unwrap();
        std::fs::write(dir.join("kit-scene.trace.tsv"), &trace).unwrap();
    }
    let lines: Vec<Vec<&str>> = trace
        .lines()
        .skip(1)
        .map(|l| l.split('\t').collect())
        .collect();
    for f in &lines {
        println!("  {} {} {} {} {}", f[0], f[4], f[5], f[6], f[14]);
    }
    let voices = lines.iter().filter(|f| f[4] != "stop").count();
    let stops = lines.iter().filter(|f| f[4] == "stop").count();
    println!(
        "kit scene: {} bytes, {voices} voices, {stops} stopped, hash 0x{:016x}",
        wav.len(),
        hash(&wav)
    );
    let patches = |rule: &str| -> Vec<&str> {
        lines
            .iter()
            .filter(|f| f[4] == rule)
            .map(|f| f[5])
            .collect()
    };
    // What each rule made, by her sets.
    assert_eq!(
        patches("own-cast"),
        ["fire_charge", "fire_charge", "boon_land", "dash"]
    );
    assert_eq!(patches("own-cut"), ["fire_out"]);
    assert_eq!(patches("own-shot"), ["fire_release"]);
    assert_eq!(patches("own-bolt-end"), ["fire_impact"]);
    assert_eq!(patches("own-guard"), ["blunt_swing", "blunt_swing"]);
    // Quickened ends (its chime falling), then Silenced (a bane lifts).
    assert_eq!(patches("own-status"), ["boon_end", "boon_land"]);
    assert_eq!(patches("own-refused"), ["fire_out"]);
    assert_eq!(patches("cast-cut"), ["fire_out"]);
    assert_eq!(
        patches("guard"),
        ["blunt_swing", "blunt_swing", "blunt_swing"]
    );
    assert_eq!(patches("parry-met"), ["parry", "swing"]);
    assert_eq!(patches("status"), ["boon_end"]);
    let words = patches("word-hit");
    assert_eq!(
        words,
        ["fire_impact"; 3]
            .iter()
            .chain(&["blunt_hit"; 3])
            .copied()
            .collect::<Vec<_>>()
    );
    assert!(stops >= 3, "the charges stopped: {stops}");
    assert_eq!((wav.len(), voices, stops), (970_244, 35, 6));
    // (Pinned again 2026-12-25, review RA3: its words are stamped as the zone tells them, a
    // tick before their areas' samples; they were 0x0448_4520_7591_ceeb stamped by the frame's
    // number, the same voices and patches seven and three ticks later. Again for its S2: her
    // Fireball's cut is asked at the frame's end, after the stagger of the same frame, whose
    // spread by the count moves from 1.034 to 1.046; it was 0x0182_ae7c_1eb9_7c68. Again for
    // review T5, the architect's answer 5: her two areas are heard as they come, the render
    // delay sooner, the bodies they caught a frame sooner; it was 0x0753_4e8c_c955_7ea6. Again
    // for T5's ceiling: a dump at the master's `FULL`, 0.9; it was 0x7421_37ef_95fa_f2f0; and
    // at 0.8, the ceiling held on the gate's own fight too; it was 0x7328_1a06_8b98_ea56.)
    assert_eq!(
        hash(&wav),
        0x4eba_0e99_ba1c_0fbc,
        "the kit's scene sounds otherwise"
    );
}
